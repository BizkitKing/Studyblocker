#!/usr/bin/env bash
set -e
sudo cp target/release/siteblock /usr/local/bin/
sudo cp siteblock.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now siteblock

