#!/usr/bin/env bash
sudo systemctl disable --now siteblock
sudo rm /etc/systemd/system/siteblock.service
sudo rm /usr/local/bin/siteblock
sudo systemctl daemon-reload

