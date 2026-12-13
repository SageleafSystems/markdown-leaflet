# Headless Wayland environment for agent screenshots. Runs sway nested under
# WLR_BACKENDS=headless with software (lavapipe) Vulkan, since there's no GPU
# passthrough. Isolated from the host seat/VT entirely — unlike running a
# nested compositor directly on the host, which can disrupt the real GNOME
# session (observed: it logged the user out).
FROM fedora:44

RUN dnf install -y --setopt=install_weak_deps=False \
      sway grim git mesa-vulkan-drivers mesa-libGL vulkan-loader \
    && dnf clean all

ENV WLR_BACKENDS=headless
ENV WAYLAND_DISPLAY=wayland-1
ENV XDG_RUNTIME_DIR=/tmp/xdg-runtime
RUN mkdir -p /tmp/xdg-runtime && chmod 700 /tmp/xdg-runtime

WORKDIR /work
