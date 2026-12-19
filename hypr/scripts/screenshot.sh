#!/usr/bin/env bash
# ================================================================
#  Screenshots and screen recording
#
#  Print            screenshot.sh full   whole screen -> file + clipboard
#  SUPER + SHIFT + S  screenshot.sh menu   snipping overlay (snip.py):
#                                         photo/video x area/window/screen;
#                                         while recording it stops instead
#
#  Screenshots from the overlay open in satty for annotating
#  (Ctrl+C copies, Ctrl+S saves), or are saved directly when the
#  overlay's "Edit" box is unchecked. Needs: grim satty wf-recorder gtk4-layer-shell
# ================================================================

SHOTS_DIR="$(xdg-user-dir PICTURES)/Screenshots"
RECORDINGS_DIR="$(xdg-user-dir VIDEOS)/Recordings"
SCRIPT_DIR="$(dirname "$(realpath "$0")")"

mkdir -p "$SHOTS_DIR" "$RECORDINGS_DIR"
stamp() { date +%Y-%m-%d_%H-%M-%S; }

# open an image in satty for annotating
annotate() {
    satty --filename "$1" \
        --output-filename "$SHOTS_DIR/$(stamp).png" \
        --copy-command wl-copy \
        --early-exit
}

record() {
    local file="$RECORDINGS_DIR/$(stamp).mp4"
    notify-send -a Screenshot "Recording started" "Press SUPER + SHIFT + S to stop"
    wf-recorder ${1:+-g "$1"} -f "$file" >/dev/null 2>&1
    notify-send -a Screenshot "Recording saved" "$file"
}

# move an image into the Screenshots folder and copy it to the clipboard
save() {
    local file="$SHOTS_DIR/$(stamp).png"
    mv "$1" "$file" && wl-copy < "$file" &&
        notify-send -a Screenshot -i "$file" "Screenshot saved" "Copied to clipboard"
}

case "$1" in
    full)
        tmp=$(mktemp --suffix=.png) && grim "$tmp" && save "$tmp"
        ;;
    menu)
        # a running recording means this press is "stop"
        if pkill -INT -x wf-recorder; then exit 0; fi

        read -r action arg < <("$SCRIPT_DIR/snip.py")
        case "$action" in
            shot)   annotate "$arg"; rm -f "$arg" ;;
            save)   save "$arg" ;;
            record) record "$arg" ;;
        esac
        ;;
    *)
        echo "usage: $0 full|menu" >&2
        exit 1
        ;;
esac
