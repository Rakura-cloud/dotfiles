# Enable Powerlevel10k instant prompt. Should stay close to the top of ~/.zshrc.
# Initialization code that may require console input (password prompts, [y/n]
# confirmations, etc.) must go above this block; everything else may go below.
if [[ -r "${XDG_CACHE_HOME:-$HOME/.cache}/p10k-instant-prompt-${(%):-%n}.zsh" ]]; then
  source "${XDG_CACHE_HOME:-$HOME/.cache}/p10k-instant-prompt-${(%):-%n}.zsh"
fi

source ~/.zsh/zsh-autosuggestions/zsh-autosuggestions.zsh
source /home/radoslav/zsh-syntax-highlighting/zsh-syntax-highlighting.zsh
source ~/powerlevel10k/powerlevel10k.zsh-theme

alias ff="fzf --preview 'bat --style=numbers --color=always --line-range :500 {}'" 
alias cl="clear"
alias ls="eza"
alias lla="eza -l -a"
alias ll="eza -l"
alias llt="eza -l -T"
alias tt="eza -T"

alias dev="cd ~/Developer"
alias des="cd ~/Desktop"
alias dow="cd ~/Downloads"
alias pic="cd ~/Pictures"
alias vid="cd ~/Videos"
alias mus="cd ~/Music"

alias vi="nvim"
alias vim="nvim"
alias fvi='bash -c "nvim \$(fzf --preview '\''bat --style=numbers --color=always --line-range :500 {}'\'')"'

alias sshconf="nvim .ssh/config"
alias zshconf="nvim ~/.zshrc"
alias nvimconf="nvim ~/.config/nvim/init.lua"

alias zshreload="source ~/.zshrc"

alias tsui="sudo tsui"

# for Arch Hyprland
alias dp=display-tui

# for Python venv
alias venv="source venv/bin/activate"

# To customize prompt, run `p10k configure` or edit ~/.p10k.zsh.
[[ ! -f ~/.p10k.zsh ]] || source ~/.p10k.zsh

