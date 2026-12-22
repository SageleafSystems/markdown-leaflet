# Motion

## Rule

Motion shows where a surface comes from or goes, and ends at its resting layout.

## Applies when

A gutter, toolbar control, search field, or resize cue changes position or visibility.

## Expected result

- Transitions are brief and do not run continuously.
- A gutter slides from its window edge without squeezing or rewrapping its content. Reversing it mid-slide continues from its current position.
- Controls that follow a gutter move with it; controls leaving a row collapse with their gap so neighboring controls do not jump.
- Disabling animation in settings makes gutter and search transitions immediate.
