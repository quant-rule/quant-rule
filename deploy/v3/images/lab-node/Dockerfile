# A single Docker-in-Docker node for the v1.8.1 lab.
#
# The lab harness reaches each node over SSH and runs `sudo docker` there. The
# image is a test tool, not a product image: it adds sshd, sudo, and the lab
# stop/start helpers to the pinned Docker-in-Docker base. It never carries a
# secret or a private key.
FROM docker:27-dind@sha256:aa3df78ecf320f5fafdce71c659f1629e96e9de0968305fe1de670e0ca9176ce

RUN apk upgrade --no-cache \
    && apk add --no-cache \
        bash \
        ca-certificates \
        curl \
        iproute2 \
        iptables \
        jq \
        openssh-server \
        openssl \
        sudo \
        tzdata \
    && ssh-keygen -A \
    && mkdir -p /root/.ssh /run/sshd /var/log \
    && chmod 700 /root/.ssh \
    && printf 'root ALL=(ALL) NOPASSWD:ALL\n' >/etc/sudoers.d/root \
    && chmod 440 /etc/sudoers.d/root

COPY sshd_config /etc/ssh/sshd_config
COPY lab-entrypoint.sh /usr/local/bin/lab-entrypoint.sh
COPY lab-start-docker.sh /usr/local/bin/lab-start-docker
COPY lab-stop-docker.sh /usr/local/bin/lab-stop-docker

RUN chmod 755 /usr/local/bin/lab-entrypoint.sh \
    /usr/local/bin/lab-start-docker \
    /usr/local/bin/lab-stop-docker

EXPOSE 22
ENTRYPOINT ["/usr/local/bin/lab-entrypoint.sh"]
