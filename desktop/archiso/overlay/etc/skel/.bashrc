# Keryx live shell. No output in scripts, redirected streams or nested shells.
[[ $- == *i* ]] || return
PS1='\[\e[1;33m\]\w \[\e[36m\]❯ \[\e[0m\]'
if [[ -t 1 && -z ${KERYX_FETCH_SHOWN:-} && ${TERM:-dumb} != dumb ]] && command -v keryx-fetch >/dev/null; then
    export KERYX_FETCH_SHOWN=1
    keryx-fetch
fi
