# TAP - Remaining Complex Tasks

## 3. Combat system design depth (medium/high)

- Define and document turn/initiative rules clearly
- Decide whether to add extra combat commands (DEFEND/FLEE/USE_ITEM)
- Validate edge cases (multiple attackers, death/resume behavior, non-hostile interactions)

the combat mechanic needs a clear, consistent design beyond “ATTACK does damage.” Concretely: define turn/initiative rules (who acts first, how turns advance, timing), decide on extra combat commands like DEFEND/FLEE/USE_ITEM (implement them or explicitly choose not to and keep behavior coherent), and verify edge cases such as multiple attackers, what happens on death/respawn, and what the server does if a player tries to attack a non‑hostile NPC.

## 4. Quest system depth (medium/high)

- Add reward distribution semantics
- Clarify progression/validation policy (when objective is consumed, repeatability, dependency support)
- Consider quest-chain/dependency model if needed

## 5. GUI/CLI interoperability validation (medium)

- Cross-test both clients against the same server session
- Ensure UX formatting changes never alter wire protocol behavior

## 6. Final submission polish (medium)

- Fill real logins and exact group contribution split in README
- Expand testing section with reproducible multiplayer scenarios
- Verify Make/Cargo commands match evaluator workflow exactly
