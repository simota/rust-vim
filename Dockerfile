FROM rust:1.92.0-slim-bookworm AS ci-environment
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates curl gcc make libncurses-dev libxt-dev libsm-dev libice-dev xvfb xclip python3 pkg-config \
    && rm -rf /var/lib/apt/lists/*
RUN curl -fL https://github.com/vim/vim/archive/refs/tags/v8.2.3995.tar.gz -o /tmp/vim.tar.gz \
    && echo '0ee1c1dd0269939e67a9904174b4f6cc8c1767c415ceb7a836c17a2db5185adb  /tmp/vim.tar.gz' | sha256sum -c - \
    && mkdir /tmp/vim && tar -xzf /tmp/vim.tar.gz --strip-components=1 -C /tmp/vim \
    && cd /tmp/vim && ./configure --with-features=big --disable-gui --with-x --prefix=/usr/local \
    && make -j2 && make install \
    && rm -rf /tmp/vim /tmp/vim.tar.gz
RUN rustup component add rustfmt clippy
WORKDIR /workspace

FROM ci-environment AS ci
COPY . .
CMD ["sh", "scripts/ci.sh"]
