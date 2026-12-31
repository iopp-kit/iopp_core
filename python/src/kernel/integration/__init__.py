"""Integration layer contracts (client operations, mapping, content) used by service runners."""

from kernel.integration.client import (
    Admit,
    ClientError,
    Content,
    ContentError,
    IdentityMap,
    Incoming,
    Map,
    MappingError,
    Read,
    Setup,
    Write,
    client_error_to_integration,
    content_error_to_integration,
    mapping_error_to_integration,
)

__all__ = [
    "Admit",
    "ClientError",
    "Content",
    "ContentError",
    "IdentityMap",
    "Incoming",
    "Map",
    "MappingError",
    "Read",
    "Setup",
    "Write",
    "client_error_to_integration",
    "content_error_to_integration",
    "mapping_error_to_integration",
]