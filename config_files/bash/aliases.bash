# Git aliases
alias glg="git log --graph --pretty=format:'%Cred%h%Creset -%C(yellow)%d%Creset %s %Cgreen(%cr) %C(bold blue)<%an>%Creset' --abbrev-commit"
alias gcg="git config --edit --global"
alias gcl="git config --edit --local"

# Clipboard (Wayland first, X11 fallback)
if command -v wl-copy &> /dev/null; then
  alias cc="wl-copy"
  alias cv="wl-paste"
elif command -v xclip &> /dev/null; then
  alias cc="xclip -selection clipboard"
  alias cv="xclip -o"
fi

# Editor & shell shortcuts
alias nvim.custom="cd ~/.config/nvim && nvim init.lua"
alias bashrc="nvim ~/.bashrc"

# Tmux
alias t_fin="tmux attach -t fin || tmux new -s fin"
