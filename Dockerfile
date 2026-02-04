FROM rust:1.82

# Install dependencies including pkg-config
RUN apt-get update && apt-get install -y \
    wget \
    build-essential \
    pkg-config \
    zlib1g-dev \
    && rm -rf /var/lib/apt/lists/*

# Download and install HDF5 1.10.11
RUN wget https://support.hdfgroup.org/ftp/HDF5/releases/hdf5-1.10/hdf5-1.10.11/src/hdf5-1.10.11.tar.gz && \
    tar -xzf hdf5-1.10.11.tar.gz && \
    cd hdf5-1.10.11 && \
    ./configure --prefix=/usr/local --enable-shared && \
    make -j$(nproc) && \
    make install && \
    ldconfig && \
    cd .. && \
    rm -rf hdf5-1.10.11 hdf5-1.10.11.tar.gz

# Set environment variables
ENV LD_LIBRARY_PATH=/usr/local/lib:$LD_LIBRARY_PATH
ENV PKG_CONFIG_PATH=/usr/local/lib/pkgconfig:$PKG_CONFIG_PATH
ENV HDF5_DIR=/usr/local

WORKDIR /app

CMD ["cargo", "run", "--release"]