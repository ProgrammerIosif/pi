# PI
A simple terminal application written in rust to practice the digits of π.

It computes the Levenshtein distance and then backtracks to get the alignment path between the input string and the string in **pi.txt**, in this case the mistakes made by the user when writting π: deletions, insertions and substitutions.

At the end it outputs the corrections and the score (the number of digits before the first mistake).

![](screenshot.png)

To run the application: 
- clone the repo 
- cd into the directory
- run the command ```cargo run```.
