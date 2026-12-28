
FROM ubuntu:latest
RUN apt-get update
RUN apt-get install -y curl
RUN curl -LO https://github.com/rattle-foundation/rattle/releases/download/v0.1.0-preview.4/rattle-x86_64-linux.tar.xz
RUN apt-get install -y --no-install-recommends xz-utils ca-certificates python3
RUN tar xf rattle-x86_64-linux.tar.xz
RUN echo "export PATH=\"$PWD/rattle-x86_64-linux:\$PATH\"" > /root/.bashrc
ENTRYPOINT /bin/bash

