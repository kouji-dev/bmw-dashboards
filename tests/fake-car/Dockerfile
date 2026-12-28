# A stand-in for the car's screen unit: Weston with its in-vehicle shell, a pretend LayerManagerControl, SSH as root,
# and with the options below a read-only disk. It runs the real ARM program. It cannot show whether the car's own screen accepts it.
#   docker build -t bmw-fake-car tests/fake-car
#   docker run -d --name bmw-fake-car -p 127.0.0.1:2222:22 --read-only --cap-add SYS_ADMIN --security-opt apparmor=unconfined \
#     --tmpfs /tmp:exec --tmpfs /run --tmpfs /var/log bmw-fake-car
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends weston openssh-server xvfb imagemagick && rm -rf /var/lib/apt/lists/*
RUN echo 'root:test' | chpasswd \
 && printf 'PermitRootLogin yes\nUseDNS no\n' >> /etc/ssh/sshd_config
COPY LayerManagerControl /usr/bin/LayerManagerControl
COPY weston.ini /etc/weston.ini
COPY uname /usr/local/bin/uname
COPY start.sh /start.sh
RUN chmod +x /usr/bin/LayerManagerControl /usr/local/bin/uname /start.sh
CMD ["/start.sh"]
