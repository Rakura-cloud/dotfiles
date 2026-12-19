#!/usr/bin/env bash
# ================================================================
#  Agent mode (SUPER + SHIFT + U cycles it, click the robot in waybar
#  for the menu, right-click cycles)
#
#  Modes:
#    off            normal sleep
#    on             the computer never goes to sleep by itself
#    smart [min]    intelligent: stays awake while a coding agent works
#                   (claude, opencode, pi, codex - in ghostty/tuios or
#                   T3 Code, see agent-activity.py) and for [min]
#                   minutes after its last response: 5, 10, 30 or 60
#
#  While awake:
#    - a systemd inhibitor blocks idle sleep and the lid switch, so
#      logind does not suspend when the lid closes
#    - closing the lid locks the screen instead (lock.sh / hyprlock)
#      and turns all displays off; opening it turns them back on.
#      The lock screen shows a robot next to Wi-Fi / battery
#      (lock-status.sh)
#  In smart mode, when the time runs out with the lid closed, the
#  computer suspends. Explicit suspend (power menu, systemctl suspend)
#  always works. Off again after a reboot / logout.
#
#  agent-mode.sh toggle                  off -> on -> smart -> off
#  agent-mode.sh set off | on | smart [5|10|30|60]
#  agent-mode.sh status                  prints the mode, exit 0 while awake
#  agent-mode.sh waybar                  JSON for the waybar module
# ================================================================

RUN="$XDG_RUNTIME_DIR"
PIDFILE="$RUN/agent-mode.pid"
MODEFILE="$RUN/agent-mode.mode"      # "on" or "smart <minutes>"
STATEFILE="$RUN/agent-mode.state"    # "<hold|idle> <last busy epoch> <agents> <busy>", written by the daemon
SAMPLEFILE="$RUN/agent-mode.sample"  # "<agents> <busy>", written by agent-activity.py
GRACEFILE="${XDG_STATE_HOME:-$HOME/.local/state}/agent-mode-grace"  # last smart minutes
SELF="$(realpath "$0")"
DIR="$(dirname "$SELF")"
LOCK="$DIR/lock.sh"
WAYBAR_SIGNAL=10   # "signal" of custom/agent-mode in waybar/config.jsonc
ICON_ON="󰚩"
ICON_OFF="󱚡"
SAMPLE_EVERY=5     # seconds between agent checks

daemon_alive() {
    [[ -r $PIDFILE ]] && kill -0 "$(< "$PIDFILE")" 2>/dev/null
}

# awake right now (on, or smart with an agent working / in its grace time)
holding() {
    daemon_alive && [[ -r $STATEFILE ]] && [[ $(cut -d' ' -f1 "$STATEFILE") == hold ]]
}

refresh_waybar() {
    pkill -RTMIN+$WAYBAR_SIGNAL -x waybar
}

lid_state() {
    # "state:      open" / "state:      closed"
    local f
    for f in /proc/acpi/button/lid/*/state; do
        [[ -r $f ]] && { awk '{print $2}' "$f"; return; }
    done
    echo open
}

# all displays on / off
dpms() {
    hyprctl dispatch "hl.dsp.dpms({ action = \"$1\" })" >/dev/null 2>&1
}

# current mode and minutes: "off", "on" or "smart"; minutes in $grace
read_mode() {
    mode=off
    grace=10
    daemon_alive && [[ -r $MODEFILE ]] && read -r mode grace < "$MODEFILE"
    [[ $grace =~ ^[0-9]+$ ]] || grace=10
}

label() {  # 60 -> "1h", 10 -> "10 min"
    if (( $1 >= 60 )); then echo "$(( $1 / 60 ))h"; else echo "$1 min"; fi
}

set_mode() {
    local new=$1 minutes=$2 text
    case $new in
        off)
            if daemon_alive; then
                kill "$(< "$PIDFILE")" 2>/dev/null
                for _ in {1..20}; do daemon_alive || break; sleep 0.05; done
            fi
            rm -f "$PIDFILE" "$MODEFILE" "$STATEFILE" "$SAMPLEFILE"
            text="Normal sleep is back (lid close suspends)."
            ;;
        on)
            echo on > "$MODEFILE"
            text="The computer stays awake. Closing the lid locks the screen."
            ;;
        smart)
            [[ $minutes =~ ^[0-9]+$ ]] && (( minutes > 0 )) || { read -r minutes < "$GRACEFILE" 2>/dev/null; }
            [[ $minutes =~ ^[0-9]+$ ]] || minutes=10
            mkdir -p "$(dirname "$GRACEFILE")" && echo "$minutes" > "$GRACEFILE"
            echo "smart $minutes" > "$MODEFILE"
            text="Awake while agents work and $(label "$minutes") after their last response."
            ;;
    esac
    if [[ $new != off ]]; then
        if daemon_alive; then
            kill -USR1 "$(< "$PIDFILE")"   # look at the new mode now
        else
            rm -f "$STATEFILE" "$SAMPLEFILE"
            setsid -f "$SELF" daemon >/dev/null 2>&1 < /dev/null
            for _ in {1..40}; do [[ -r $STATEFILE ]] && break; sleep 0.05; done
        fi
    fi
    refresh_waybar
    local title="Agent mode off"
    [[ $new == on ]] && title="$ICON_ON Agent mode on"
    [[ $new == smart ]] && title="$ICON_ON Agent mode: intelligent"
    notify-send -a "Agent mode" -i computer "$title" "$text" 2>/dev/null
}

case "$1" in
    set)
        case $2 in
            off|on|smart) set_mode "$2" "$3" ;;
            *) echo "usage: $(basename "$0") set off|on|smart [5|10|30|60]" >&2; exit 2 ;;
        esac
        ;;
    toggle)
        read_mode
        case $mode in
            off) set_mode on ;;
            on) set_mode smart ;;
            *) set_mode off ;;
        esac
        ;;
    on|off) set_mode "$1" ;;
    status)
        read_mode
        echo "$mode"
        holding
        ;;
    daemon)
        # Keeps the inhibitor while awake. Lid closes while awake: lock the
        # screen, then turn every display off (laptop panel and external
        # ones). Lid opens: displays back on, showing the lock screen.
        echo $$ > "$PIDFILE"
        holder=""      # process group of systemd-inhibit while awake
        lid_handled=0  # lid was closed while awake: displays are off
        last_busy=0
        agents=0 busy=0
        sampler=""
        next_sample=0

        release() {
            [[ -n $holder ]] && kill -TERM -- "-$holder" 2>/dev/null
            holder=""
        }
        cleanup() {
            release
            [[ -n $sampler ]] && kill "$sampler" 2>/dev/null
            rm -f "$PIDFILE" "$STATEFILE" "$SAMPLEFILE"
            # turning agent mode off with the lid closed must not leave the
            # displays dark
            (( lid_handled )) && dpms on
            exit 0
        }
        trap cleanup TERM INT
        trap 'next_sample=0' USR1   # mode changed: check again now

        prev_lid=$(lid_state)
        prev_hold=""
        while true; do
            now=$EPOCHSECONDS

            # agent check, in the background so the lid watch stays fast
            if [[ -n $sampler ]] && ! kill -0 "$sampler" 2>/dev/null; then
                sampler=""
                [[ -r $SAMPLEFILE ]] && read -r agents busy < "$SAMPLEFILE"
                (( busy > 0 )) && last_busy=$now
            fi
            if [[ -z $sampler ]] && (( now >= next_sample )); then
                "$DIR/agent-activity.py" > "$SAMPLEFILE.tmp" 2>/dev/null \
                    && mv "$SAMPLEFILE.tmp" "$SAMPLEFILE" &
                sampler=$!
                next_sample=$(( now + SAMPLE_EVERY ))
            fi

            mode=on grace=10
            [[ -r $MODEFILE ]] && read -r mode grace < "$MODEFILE"
            [[ $grace =~ ^[0-9]+$ ]] || grace=10
            hold=idle
            if [[ $mode == on ]] || (( now - last_busy < grace * 60 && last_busy > 0 )); then
                hold=hold
            fi

            if [[ $hold != "$prev_hold" ]]; then
                if [[ $hold == hold ]]; then
                    # tail ends the lock if this daemon is killed without cleanup
                    setsid systemd-inhibit \
                        --what=idle:handle-lid-switch \
                        --who="Agent mode" \
                        --why="Agent mode: no sleep, lid close locks instead" \
                        --mode=block \
                        tail --pid=$$ -f /dev/null >/dev/null 2>&1 &
                    holder=$!
                else
                    release
                    # lid already closed (screen locked, displays off) and
                    # nothing left to wait for: sleep now
                    (( lid_handled )) && systemctl suspend
                fi
                prev_hold=$hold
                refresh_waybar
            fi
            echo "$hold $last_busy $agents $busy" > "$STATEFILE"

            cur_lid=$(lid_state)
            if [[ $cur_lid == closed && $prev_lid != closed && $hold == hold ]]; then
                lid_handled=1
                "$LOCK" >/dev/null 2>&1 &
                disown
                # give hyprlock time to take over the screen first
                for _ in {1..30}; do pidof -q hyprlock && break; sleep 0.1; done
                sleep 0.5
                dpms off
            elif [[ $cur_lid == open && $prev_lid == closed ]] && (( lid_handled )); then
                lid_handled=0
                dpms on
            fi
            prev_lid=$cur_lid

            sleep 1 &
            wait $!
        done
        ;;
    waybar)
        read_mode
        icon=$ICON_OFF class=off tip="Agent mode off\nNormal sleep\nClick for the menu, SUPER + SHIFT + U cycles"
        text=$icon
        if [[ $mode == on ]]; then
            text=$ICON_ON class=on
            tip="Agent mode on\nNo sleep, lid close locks the screen"
        elif [[ $mode == smart ]]; then
            read -r state last agents busy < "$STATEFILE" 2>/dev/null
            # small number at the icon's top left: minutes kept awake after the last response
            n=$grace; (( n >= 60 )) && n="$(( n / 60 ))h"
            num="<span size='xx-small' rise='6500'>$n</span>"
            if [[ $state == hold ]]; then
                text="$ICON_ON$num" class=smart-grace   # awake, counting down
                if (( busy > 0 )); then class=smart-working; tip="Intelligent: $busy of $agents agents working"
                else tip="Intelligent: awake for $(( (last + grace * 60 - EPOCHSECONDS + 59) / 60 )) more min (last response $(( (EPOCHSECONDS - last) / 60 )) min ago)"
                fi
            else
                text="$ICON_OFF$num" class=smart-idle
                tip="Intelligent: no agent working, normal sleep\n${agents:-0} agents running"
            fi
            tip+="\n$(label "$grace") after the last response"
        fi
        printf '{"text":"%s","class":"%s","tooltip":"%s"}\n' "$text" "$class" "$tip"
        ;;
    *)
        echo "usage: $(basename "$0") toggle|set off|on|smart [min]|status|waybar" >&2
        exit 2
        ;;
esac
