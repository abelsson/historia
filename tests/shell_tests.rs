use historia::shell::init_script;

#[test]
fn zsh_script_contains_precmd_hook() {
    let script = init_script("zsh");
    assert!(script.contains("__historia_precmd"));
    assert!(script.contains("add-zsh-hook precmd __historia_precmd"));
}

#[test]
fn zsh_script_contains_ctrl_r_binding() {
    let script = init_script("zsh");
    assert!(script.contains("bindkey '^R' __historia_search"));
    assert!(script.contains("zle -N __historia_search"));
}

#[test]
fn zsh_script_contains_search_widget() {
    let script = init_script("zsh");
    assert!(script.contains("LBUFFER="));
    assert!(script.contains(" search"));
}

#[test]
fn zsh_script_captures_exit_code() {
    let script = init_script("zsh");
    assert!(script.contains("local exit_code=$?"));
    assert!(script.contains("--exit-code"));
}

#[test]
fn zsh_script_git_repo_args_are_split() {
    let script = init_script("zsh");
    // The --git-repo flag and value must be separate expansions
    assert!(script.contains("${git_repo:+--git-repo}"));
    assert!(script.contains("${git_repo:+\"$git_repo\"}"));
}

#[test]
fn bash_script_contains_prompt_command() {
    let script = init_script("bash");
    assert!(script.contains("PROMPT_COMMAND="));
    assert!(script.contains("__historia_prompt_command"));
}

#[test]
fn bash_script_contains_ctrl_r_binding() {
    let script = init_script("bash");
    assert!(script.contains("bind -x"));
    assert!(script.contains("\\C-r"));
}

#[test]
fn bash_script_contains_readline_integration() {
    let script = init_script("bash");
    assert!(script.contains("READLINE_LINE="));
    assert!(script.contains("READLINE_POINT="));
}

#[test]
fn bash_script_deduplicates_commands() {
    let script = init_script("bash");
    assert!(script.contains("__historia_last_command"));
}

#[test]
fn unsupported_shell_outputs_error() {
    let script = init_script("fish");
    assert!(script.contains("unsupported shell"));
    assert!(script.contains("fish"));
}
