use std::env;

pub fn init_script(shell: &str) -> String {
    let historia_bin = env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "historia".to_string());

    match shell {
        "zsh" => zsh_script(&historia_bin),
        "bash" => bash_script(&historia_bin),
        _ => format!("echo \"historia: unsupported shell '{shell}'\" >&2"),
    }
}

fn zsh_script(bin: &str) -> String {
    format!(
        r#"# Historia shell integration for zsh
# Add to .zshrc: eval "$(historia init zsh)"

__historia_precmd() {{
    local exit_code=$?
    local last_cmd
    last_cmd="${{$(fc -ln -1)## }}"
    [ -z "$last_cmd" ] && return

    local git_repo=""
    if git rev-parse --show-toplevel &>/dev/null; then
        git_repo="$(git rev-parse --show-toplevel)"
    fi

    {bin} add --command "$last_cmd" --dir "$PWD" --exit-code "$exit_code" ${{git_repo:+--git-repo}} ${{git_repo:+"$git_repo"}} &>/dev/null &!
}}

__historia_search() {{
    local git_repo=""
    if git rev-parse --show-toplevel &>/dev/null; then
        git_repo="$(git rev-parse --show-toplevel)"
    fi
    local selected
    selected="$({bin} search --dir "$PWD" ${{git_repo:+--git-repo}} ${{git_repo:+"$git_repo"}} </dev/tty)"
    if [ -n "$selected" ]; then
        LBUFFER="$selected"
        RBUFFER=""
    fi
    zle reset-prompt
}}

autoload -Uz add-zsh-hook
add-zsh-hook precmd __historia_precmd

zle -N __historia_search
bindkey '^R' __historia_search
"#
    )
}

fn bash_script(bin: &str) -> String {
    format!(
        r#"# Historia shell integration for bash
# Add to .bashrc: eval "$(historia init bash)"

__historia_last_command=""

__historia_prompt_command() {{
    local exit_code=$?
    local last_cmd
    last_cmd="$(HISTTIMEFORMAT= history 1 | sed 's/^ *[0-9]* *//')"

    if [ "$last_cmd" != "$__historia_last_command" ] && [ -n "$last_cmd" ]; then
        __historia_last_command="$last_cmd"

        local git_repo=""
        if git rev-parse --show-toplevel &>/dev/null; then
            git_repo="$(git rev-parse --show-toplevel)"
        fi

        {bin} add --command "$last_cmd" --dir "$PWD" --exit-code "$exit_code" ${{git_repo:+--git-repo}} ${{git_repo:+"$git_repo"}} &>/dev/null &
    fi
}}

__historia_search() {{
    local git_repo=""
    if git rev-parse --show-toplevel &>/dev/null; then
        git_repo="$(git rev-parse --show-toplevel)"
    fi
    local selected
    selected="$({bin} search --dir "$PWD" ${{git_repo:+--git-repo}} ${{git_repo:+"$git_repo"}} </dev/tty)"
    if [ -n "$selected" ]; then
        READLINE_LINE="$selected"
        READLINE_POINT=${{#selected}}
    fi
}}

PROMPT_COMMAND="__historia_prompt_command;${{PROMPT_COMMAND}}"
bind -x '"\C-r": __historia_search'
"#
    )
}
