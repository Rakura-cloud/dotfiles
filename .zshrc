#
# ~/.zshrc
#

# Powerlevel10k instant prompt: keep this near the top.
# Anything that needs console input (password prompts, [y/n]) goes above it.
if [[ -r "${XDG_CACHE_HOME:-$HOME/.cache}/p10k-instant-prompt-${(%):-%n}.zsh" ]]; then
  source "${XDG_CACHE_HOME:-$HOME/.cache}/p10k-instant-prompt-${(%):-%n}.zsh"
fi

export PATH="$HOME/.local/bin:$PATH"

# History
HISTFILE=~/.zsh_history
HISTSIZE=10000
SAVEHIST=10000
setopt share_history hist_ignore_dups hist_ignore_space

# Completion (case-insensitive, menu selection with arrow keys)
autoload -Uz compinit && compinit
zstyle ':completion:*' matcher-list 'm:{a-z}={A-Z}'
zstyle ':completion:*' menu select

setopt autocd   # type a directory name to cd into it

# Keys: emacs-style line editing; Up/Down search history by what's typed
bindkey -e
autoload -Uz up-line-or-beginning-search down-line-or-beginning-search
zle -N up-line-or-beginning-search
zle -N down-line-or-beginning-search
bindkey '^[[A' up-line-or-beginning-search
bindkey '^[[B' down-line-or-beginning-search
bindkey '^[[H' beginning-of-line
bindkey '^[[F' end-of-line
bindkey '^[[3~' delete-char
bindkey '^[[1;5C' forward-word    # Ctrl+Right
bindkey '^[[1;5D' backward-word   # Ctrl+Left

alias ls='ls --color=auto'
alias grep='grep --color=auto'

alias claude='claude --dangerously-skip-permissions'

alias cl='clear'
alias dow='cd ~/Downloads'
alias pro='cd ~/Projects'
alias doc='cd ~/Documents'

# Plugins (pacman: zsh-autosuggestions zsh-syntax-highlighting)
source /usr/share/zsh/plugins/zsh-autosuggestions/zsh-autosuggestions.zsh 2>/dev/null

# Prompt: Powerlevel10k (git clone in ~/.local/share/powerlevel10k)
# Run `p10k configure` to change its look; it writes ~/.p10k.zsh
source ~/.local/share/powerlevel10k/powerlevel10k.zsh-theme
[[ -f ~/.p10k.zsh ]] && source ~/.p10k.zsh

# Syntax highlighting must be sourced last
source /usr/share/zsh/plugins/zsh-syntax-highlighting/zsh-syntax-highlighting.zsh 2>/dev/null

# opencode
export PATH=/home/radoslav/.opencode/bin:$PATH

# Default editor
export EDITOR=nvim VISUAL=nvim

# Show an image in the terminal (works inside tuios panes)
alias icat="kitten icat"
[ -f ~/.config/hass/env ] && source ~/.config/hass/env
