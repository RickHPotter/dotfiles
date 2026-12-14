# User local bin
case ":$PATH:" in
  *":$HOME/bin:"*) ;;
  *) [ -d "$HOME/bin" ] && export PATH="$HOME/bin:$PATH" ;;
esac

# Go workspace (for `go install` binaries)
export GOPATH="$HOME/go"
export GOBIN="$GOPATH/bin"
case ":$PATH:" in
  *":$GOBIN:"*) ;;
  *) export PATH="$PATH:$GOBIN" ;;
esac

# Neovim as default editor
if [ -n "${NVIM_LISTEN_ADDRESS:-}" ] && command -v nvr &> /dev/null; then
  alias nvim='nvr -cc split --remote-wait +"set bufhidden=wipe"'
  export VISUAL='nvr -cc split --remote-wait +"set bufhidden=wipe"'
  export EDITOR='nvr -cc split --remote-wait +"set bufhidden=wipe"'
else
  export VISUAL="nvim"
  export EDITOR="nvim"
fi

# NVM (Node Version Manager)
export NVM_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/nvm"
[ -s "$NVM_DIR/nvm.sh" ] || export NVM_DIR="$HOME/.nvm"
[ -s "$NVM_DIR/nvm.sh" ] && \. "$NVM_DIR/nvm.sh"
[ -s "$NVM_DIR/bash_completion" ] && \. "$NVM_DIR/bash_completion"
