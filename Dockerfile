# =============================================================================
# ZjShot Docker 构建文件
# =============================================================================
# 使用方法:
#   构建: docker build -t zjshot:latest .
#   运行: docker run --rm -v $(pwd):/output zjshot:latest --fullscreen --save /output
# =============================================================================

# 阶段 1: 构建器
FROM rust:1.75-bookworm AS builder

# 安装构建依赖
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libx11-dev \
    libxcursor-dev \
    libxfixes-dev \
    libxi-dev \
    libxrandr-dev \
    libgtk-3-dev \
    libgdk-pixbuf2.0-dev \
    libglib2.0-dev \
    libopencv-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# 缓存依赖
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs
RUN cargo build --release && rm -rf src

# 复制源代码并构建
COPY . .
RUN touch src/main.rs && cargo build --release

# 阶段 2: 运行时
FROM debian:bookworm-slim

# 安装运行时依赖
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    libx11-6 \
    libxcursor1 \
    libxfixes3 \
    libxi6 \
    libxrandr2 \
    libgtk-3-0 \
    libgdk-pixbuf2.0-0 \
    libglib2.0-0 \
    libopencv-core406 \
    libopencv-imgproc406 \
    fonts-noto-cjk \
    && rm -rf /var/lib/apt/lists/* \
    && apt-get clean

# 创建非 root 用户
RUN groupadd -r zjshot && useradd -r -g zjshot zjshot

# 复制二进制文件
COPY --from=builder /app/target/release/zjshot /usr/local/bin/zjshot

# 复制默认配置
COPY --from=builder /app/docs/config.example.toml /etc/zjshot/config.toml

# 创建配置目录和数据目录
RUN mkdir -p /home/zjshot/.config/zjshot /home/zjshot/screenshots \
    && chown -R zjshot:zjshot /home/zjshot

# 设置环境变量
ENV ZJSHOT_CONFIG=/etc/zjshot/config.toml
ENV RUST_LOG=info

# 切换到非 root 用户
USER zjshot

# 工作目录
WORKDIR /home/zjshot

# 健康检查
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD zjshot --version || exit 1

# 入口点
ENTRYPOINT ["zjshot"]

# 默认命令
CMD ["--help"]

# =============================================================================
# 多平台构建说明
# =============================================================================
# 
# 1. 安装 buildx (Docker 19.03+)
#    docker buildx create --use
#
# 2. 构建多平台镜像
#    docker buildx build \
#      --platform linux/amd64,linux/arm64 \
#      -t zjshot:latest \
#      -t zjshot:0.1.0 \
#      --push .
#
# 3. 推送到 Docker Hub
#    docker buildx build \
#      --platform linux/amd64,linux/arm64 \
#      -t username/zjshot:latest \
#      --push .
#
# =============================================================================
# 使用示例
# =============================================================================
#
# 基本用法:
#   docker run --rm -v $(pwd):/output zjshot:latest --fullscreen --save /output
#
# 交互模式:
#   docker run --rm -it \
#     -e DISPLAY=$DISPLAY \
#     -v /tmp/.X11-unix:/tmp/.X11-unix \
#     -v $(pwd):/output \
#     zjshot:latest --area --save /output
#
# 使用自定义配置:
#   docker run --rm \
#     -v $(pwd)/my-config.toml:/etc/zjshot/config.toml:ro \
#     -v $(pwd):/output \
#     zjshot:latest --fullscreen --save /output
#
# =============================================================================
