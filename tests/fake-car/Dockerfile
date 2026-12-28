# A stand-in for the car's screen unit: Weston with its in-vehicle shell, a pretend LayerManagerControl, SSH as root,
# a pretend iDrive that loads the menu entry (idrive.cpp), and with the options below a read-only disk. It runs the real ARM program. It cannot show whether the car's own screen accepts it.
#   docker build -t bmw-fake-car tests/fake-car
#   docker run -d --name bmw-fake-car -p 127.0.0.1:2222:22 --read-only --cap-add SYS_ADMIN --security-opt apparmor=unconfined \
#     --tmpfs /tmp:exec --tmpfs /run --tmpfs /var/log --tmpfs /var/local:noexec bmw-fake-car
FROM debian:bookworm-slim AS idrive
RUN apt-get update && apt-get install -y --no-install-recommends g++-arm-linux-gnueabihf
COPY idrive.cpp /
RUN arm-linux-gnueabihf-g++ -std=gnu++11 -O1 -Wall -Wextra -rdynamic -Wl,--disable-new-dtags,-rpath,/usr/arm-linux-gnueabihf/lib -o /HmiMain3D /idrive.cpp

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends weston openssh-server xvfb imagemagick && rm -rf /var/lib/apt/lists/*
RUN echo 'root:test' | chpasswd \
 && printf 'PermitRootLogin yes\nUseDNS no\n' >> /etc/ssh/sshd_config
COPY --from=idrive /usr/arm-linux-gnueabihf/lib /usr/arm-linux-gnueabihf/lib
COPY --from=idrive /HmiMain3D /usr/bin/HmiMain3D
COPY systemctl /usr/local/bin/systemctl
COPY LayerManagerControl /usr/bin/LayerManagerControl
COPY weston.ini /etc/weston.ini
COPY uname /usr/local/bin/uname
COPY start.sh /start.sh
RUN chmod +x /usr/bin/LayerManagerControl /usr/local/bin/uname /usr/local/bin/systemctl /start.sh \
 && ln -s /usr/arm-linux-gnueabihf/lib/ld-linux-armhf.so.3 /lib/ && mkdir -p /opt/hmi/data/ro/Plugins/EntryCarPlay \
 && echo '<id>210</id>' > /opt/hmi/data/ro/Plugins/EntryCarPlay/EntryCarPlay.manifest
CMD ["/start.sh"]
