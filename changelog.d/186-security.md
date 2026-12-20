### Security

- Cameras: a camera without TLS is reached only on the trusted LAN segment, with a warning about
  its password; an HTTPS camera whose certificate the system does not trust is pinned by
  fingerprint, and its credentials stay in the system's secret store. A camera picture never
  feeds the emergency stop, the interlocking or automation (R-HW-26, ADR-0044).
