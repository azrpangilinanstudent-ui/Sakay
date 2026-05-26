# SakayKa?

### One-Line Description
A hardware-free, local QR-code ticketing micro-escrow engine powering inclusive transport payments across Philippine Jeepney networks.

### Problem
Commuters in Metro Manila waste up to 30 minutes daily lining up for separate physical tickets between the MRT-3 and informal Beep-deficient traditional Jeepneys, forcing unbanked passengers to carry heavy coin change and leaving drivers vulnerable to short-changed fares during rush hour.

### Solution
Commuters load an e-wallet with PH-stablecoins (like PHPC or local USDC anchors) to scan a driver’s static QR code, which triggers a Soroban contract to securely lock the maximum route fare (₱35) and programmatically refund the difference upon scanning out.

### Timeline
* **Phase 1:** Core Soroban Ride Validation Execution Engine (Complete bootcamp MVP).
* **Phase 2:** Static sticker printable QR layout template generators linked directly with mobile transaction payloads.

### Contract ID:
CC4FC3SHMBV2FZ66LGBUR6MD7VL3ZANQWTFRXQ4HDAD66E5KKHD2RJR4

### Stellar Features Used
* **Soroban Smart Contracts:** Secure and automated split-payout distribution logic.
* **Stablecoin Integration:** Settlement matching actual local currency valuation (PHP equivalency structures).
* **Low-Cost Micropayments:** Near-zero overhead optimized for frequent sub-dollar regional transport fees.

---

## 🛠️ Local Development & Deployment Guide

### Prerequisites
* **Rust Toolchain:** `rustc 1.75.0+`
* **Soroban CLI**

### How to Build
```bash
soroban contract build