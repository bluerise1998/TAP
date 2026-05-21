use rustyline::completion::{Completer, Pair};
use rustyline::error::ReadlineError;
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::history::DefaultHistory;
use rustyline::validate::Validator;
use rustyline::{Context, Editor, Helper};
use std::io::Result;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

const COMPLETIONS: &[&str] = &[
    "LOOK",
    "STATUS",
    "INVENTORY",
    "WHO",
    "QUESTS",
    "MOVE ",
    "MOVE north",
    "MOVE south",
    "MOVE east",
    "MOVE west",
    "TAKE ",
    "DROP ",
    "TALK ",
    "ATTACK ",
    "QUEST ",
    "CHAT GLOBAL ",
    "CHAT ROOM ",
    "CHAT GROUP ",
    "GROUP CREATE",
    "GROUP INVITE ",
    "GROUP JOIN ",
    "GROUP LEAVE",
    "QUIT",
    "HELP",
];

#[derive(Default)]
struct CommandHelper;

impl Completer for CommandHelper {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Pair>)> {
        let prefix = line[..pos].to_ascii_uppercase();
        let matches = COMPLETIONS
            .iter()
            .filter(|cmd| cmd.starts_with(&prefix))
            .map(|cmd| Pair {
                display: (*cmd).to_string(),
                replacement: (*cmd).to_string(),
            })
            .collect::<Vec<_>>();
        Ok((0, matches))
    }
}

impl Hinter for CommandHelper {
    type Hint = String;
}

impl Highlighter for CommandHelper {}
impl Validator for CommandHelper {}
impl Helper for CommandHelper {}

pub struct InputBuffer {
    receiver: Receiver<KeyAction>,
}

impl InputBuffer {
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || run_input_loop(sender));
        Self { receiver }
    }

    pub fn poll_input(&mut self, timeout: Duration) -> Result<Option<KeyAction>> {
        match self.receiver.recv_timeout(timeout) {
            Ok(action) => Ok(Some(action)),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Ok(Some(KeyAction::Quit)),
        }
    }
}

pub enum KeyAction {
    Continue,
    Command(String),
    Quit,
}

fn run_input_loop(sender: Sender<KeyAction>) {
    let mut editor = match Editor::<CommandHelper, DefaultHistory>::new() {
        Ok(editor) => editor,
        Err(_) => {
            let _ = sender.send(KeyAction::Quit);
            return;
        }
    };
    editor.set_helper(Some(CommandHelper));

    loop {
        let line = editor.readline("> ");
        match line {
            Ok(command) => {
                let command = command.trim().to_string();
                if command.is_empty() {
                    let _ = sender.send(KeyAction::Continue);
                    continue;
                }
                let _ = editor.add_history_entry(command.as_str());
                if sender.send(KeyAction::Command(command)).is_err() {
                    return;
                }
            }
            Err(ReadlineError::Interrupted) | Err(ReadlineError::Eof) => {
                let _ = sender.send(KeyAction::Quit);
                return;
            }
            Err(_) => {
                let _ = sender.send(KeyAction::Quit);
                return;
            }
        }
    }
}
