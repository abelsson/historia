# Shell history project: historia

## Goal

Create a rust based shell history manager called historia.

Historia should remember the history of typed commands in a unix shell.

Historia should remember the context of each command:

 - The current directory
 - The current git repository (if any)

Historia should support fuzzy finding (like fzf) to search this
history, similar to Ctrl-R in bash and zsh.

Historia should be able to be integrated with multiple shells,
inclusing zsh and bash.

## Development design

- It should have a small set of dependencies, carefully curated and
  thought out.

- It should be written in rust.

- It is developed in a nix environment, a shell.nix should be created
  for all needed tools.

- History should be stored in a sqlite file.

- Start with a basic feature set with a clean design, to be extended
  with more functionality later.

## Development process

- Please create an empty git repo in this directory.

- Please make commits for every major development step, so that the
  development history can be tracked.

- Start by creating a plan.md to describe the implementation steps and
  plans. Do not start coding until the user has reviewed and approved
  the plan.
