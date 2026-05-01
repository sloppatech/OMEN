# EXP 002: OMEN in a Virtual Machine

- **Date:** TBA
- **Status:** Proposed
- **Related ADRs:** TBA
- **Models tested:** TBD
- **Hardware:** RTX 3090 24 GB, LM Studio, ~10 tok/s, secondary PC to run Virtual Machine through QEMU/KVM attached via Network to Host, follow up experiment with larger LLM models through rented GPU inference

# Description

OMEN is given root access to a virtual machine ([Fedora Server 43](https://fedoraproject.org/server/download/)) to test newly implemented features. This will allow OMEN to install new software if necessary. Observations will be recorded and considered in further OMEN development. 