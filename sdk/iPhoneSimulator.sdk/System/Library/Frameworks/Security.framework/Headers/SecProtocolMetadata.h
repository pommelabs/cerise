/* cerise: sec_protocol_metadata, what a TLS handshake negotiated. Written
   from Apple's Security documentation. */
#ifndef _CERISE_SECURITY_SECPROTOCOLMETADATA_H_
#define _CERISE_SECURITY_SECPROTOCOLMETADATA_H_
#include <Security/SecProtocolOptions.h>
CF_ASSUME_NONNULL_BEGIN
__BEGIN_DECLS
const char * _Nullable sec_protocol_metadata_get_negotiated_protocol(sec_protocol_metadata_t metadata) API_AVAILABLE(ios(12.0));
_Nullable dispatch_data_t sec_protocol_metadata_copy_peer_public_key(sec_protocol_metadata_t metadata) API_AVAILABLE(ios(12.0));
tls_protocol_version_t sec_protocol_metadata_get_negotiated_tls_protocol_version(sec_protocol_metadata_t metadata) API_AVAILABLE(ios(13.0));
tls_ciphersuite_t sec_protocol_metadata_get_negotiated_tls_ciphersuite(sec_protocol_metadata_t metadata) API_AVAILABLE(ios(13.0));
bool sec_protocol_metadata_get_early_data_accepted(sec_protocol_metadata_t metadata) API_AVAILABLE(ios(12.0));
bool sec_protocol_metadata_access_peer_certificate_chain(sec_protocol_metadata_t metadata, void (^handler)(sec_certificate_t certificate)) API_AVAILABLE(ios(12.0));
bool sec_protocol_metadata_access_ocsp_response(sec_protocol_metadata_t metadata, void (^handler)(dispatch_data_t ocsp_data)) API_AVAILABLE(ios(12.0));
bool sec_protocol_metadata_access_supported_signature_algorithms(sec_protocol_metadata_t metadata, void (^handler)(uint16_t signature_algorithm)) API_AVAILABLE(ios(12.0));
const char * _Nullable sec_protocol_metadata_get_server_name(sec_protocol_metadata_t metadata) API_AVAILABLE(ios(12.0));
bool sec_protocol_metadata_peers_are_equal(sec_protocol_metadata_t metadataA, sec_protocol_metadata_t metadataB) API_AVAILABLE(ios(12.0));
bool sec_protocol_metadata_challenge_parameters_are_equal(sec_protocol_metadata_t metadataA, sec_protocol_metadata_t metadataB) API_AVAILABLE(ios(12.0));
_Nullable dispatch_data_t sec_protocol_metadata_create_secret(sec_protocol_metadata_t metadata, size_t label_len, const char *label, size_t exporter_length) API_AVAILABLE(ios(12.0));
__END_DECLS
CF_ASSUME_NONNULL_END
#endif
