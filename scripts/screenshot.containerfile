# Headless Wayland environment for agent screenshots. Runs sway nested under
# WLR_BACKENDS=headless with software (lavapipe) Vulkan, since there's no GPU
# passthrough. Isolated from the host seat/VT entirely — unlike running a
# nested compositor directly on the host, which can disrupt the real GNOME
# session (observed: it logged the user out).
#
# The binary is built on the host (screenshot.sh mounts it in read-only, not rebuilt here), so
# this image's glibc must be at least as new as the host toolchain's -- otherwise the app fails
# to start with "GLIBC_x.xx not found" and grim only ever captures a blank screen. Bump this tag
# if that happens on a newer host; there is no single version that works for every host's glibc.
FROM fedora:45

RUN dnf install -y --setopt=install_weak_deps=False \
      sway grim git mesa-vulkan-drivers mesa-libGL vulkan-loader \
    && dnf clean all

ENV WLR_BACKENDS=headless
ENV WAYLAND_DISPLAY=wayland-1
ENV XDG_RUNTIME_DIR=/tmp/xdg-runtime
RUN mkdir -p /tmp/xdg-runtime && chmod 700 /tmp/xdg-runtime

WORKDIR /work
