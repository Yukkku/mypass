# bash completion for mypass-cli

_mypass_cli() {
    local cur="${COMP_WORDS[COMP_CWORD]}"
    COMPREPLY=()

    # Only the first argument gets completed
    if [[ $COMP_CWORD -ne 1 ]]; then
        return
    fi

    if [[ $cur == -* ]]; then
        mapfile -t COMPREPLY < <(compgen -W '-l --list -h --help -V --version' -- "$cur")
        return
    fi

    local name
    while IFS= read -r name; do
        if [[ $name == "$cur"* ]]; then
            COMPREPLY+=("$name")
        fi
    done < <("${COMP_WORDS[0]}" --list 2>/dev/null)
}

complete -F _mypass_cli mypass-cli
