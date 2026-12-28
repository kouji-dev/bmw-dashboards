#!/bin/sh
mkdir -p /run/sshd /run/system/0 && chmod 700 /run/system/0
echo '0(0x0),' > /run/order
/usr/sbin/sshd
Xvfb :1 -screen 0 1280x480x24 &
sleep 1
export XDG_RUNTIME_DIR=/run/system/0 DISPLAY=:1
exec weston --backend=x11-backend.so --use-pixman --width=1280 --height=480 --shell=ivi-shell.so --socket=wayland-0 --config=/etc/weston.ini --log=/var/log/weston.log
