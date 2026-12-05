FROM ubuntu:24.04
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y curl build-essential libssl-dev pkg-config clang libclang-dev cmake ffmpeg python3-pip
RUN pip3 install yt-dlp --break-system-packages
RUN curl https://sh.rustup.rs -sSf | sh -s -- -y
ENV PATH="/root/.cargo/bin:${PATH}"
WORKDIR /usr/src/app
COPY . .
RUN cargo build --release
# 08-25 補返（rebuild 時跌咗）：systemd ExecStart 用 `sov-data-cli serve` 形式 call，
# ENTRYPOINT 指返 release binary 先行到（舊 image 有、新 build 冇咗 → exec "serve" not found crash loop）
ENTRYPOINT ["/usr/src/app/target/release/sov-data-cli"]
