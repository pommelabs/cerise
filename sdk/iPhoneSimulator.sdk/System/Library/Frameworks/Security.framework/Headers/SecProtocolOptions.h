/* cerise: sec_protocol_options, the TLS settings of a Network framework
   connection, and the identity, certificate and trust objects they carry.
   Written from Apple's Security documentation. */
#ifndef _CERISE_SECURITY_SECPROTOCOLOPTIONS_H_
#define _CERISE_SECURITY_SECPROTOCOLOPTIONS_H_
#include <Security/SecProtocolObject.h>
#include <Security/SecProtocolTypes.h>
#include <Security/CipherSuite.h>
#include <Security/SecBase.h>
#include <Security/SecTrust.h>
#include <dispatch/dispatch.h>
CF_ASSUME_NONNULL_BEGIN
SEC_OBJECT_DECL(sec_object);
SEC_OBJECT_DECL(sec_trust);
SEC_OBJECT_DECL(sec_identity);
SEC_OBJECT_DECL(sec_certificate);
SEC_OBJECT_DECL(sec_protocol_options);
SEC_OBJECT_DECL(sec_protocol_metadata);
__BEGIN_DECLS
SEC_RETURNS_RETAINED _Nullable sec_trust_t sec_trust_create(SecTrustRef trust) API_AVAILABLE(ios(12.0));
SecTrustRef sec_trust_copy_ref(sec_trust_t trust) API_AVAILABLE(ios(12.0));
SEC_RETURNS_RETAINED _Nullable sec_identity_t sec_identity_create(SecIdentityRef identity) API_AVAILABLE(ios(12.0));
SEC_RETURNS_RETAINED _Nullable sec_identity_t sec_identity_create_with_certificates(SecIdentityRef identity, CFArrayRef certificates) API_AVAILABLE(ios(12.0));
_Nullable SecIdentityRef sec_identity_copy_ref(sec_identity_t identity) API_AVAILABLE(ios(12.0));
_Nullable CFArrayRef sec_identity_copy_certificates_ref(sec_identity_t identity) API_AVAILABLE(ios(12.0));
SEC_RETURNS_RETAINED _Nullable sec_certificate_t sec_certificate_create(SecCertificateRef certificate) API_AVAILABLE(ios(12.0));
SecCertificateRef sec_certificate_copy_ref(sec_certificate_t certificate) API_AVAILABLE(ios(12.0));

bool sec_protocol_options_are_equal(sec_protocol_options_t optionsA, sec_protocol_options_t optionsB) API_AVAILABLE(ios(13.0));
void sec_protocol_options_set_local_identity(sec_protocol_options_t options, sec_identity_t identity) API_AVAILABLE(ios(12.0));
void sec_protocol_options_append_tls_ciphersuite(sec_protocol_options_t options, tls_ciphersuite_t ciphersuite) API_AVAILABLE(ios(13.0));
void sec_protocol_options_append_tls_ciphersuite_group(sec_protocol_options_t options, tls_ciphersuite_group_t group) API_AVAILABLE(ios(13.0));
void sec_protocol_options_set_min_tls_protocol_version(sec_protocol_options_t options, tls_protocol_version_t version) API_AVAILABLE(ios(13.0));
void sec_protocol_options_set_max_tls_protocol_version(sec_protocol_options_t options, tls_protocol_version_t version) API_AVAILABLE(ios(13.0));
tls_protocol_version_t sec_protocol_options_get_default_min_tls_protocol_version(void) API_AVAILABLE(ios(13.0));
tls_protocol_version_t sec_protocol_options_get_default_max_tls_protocol_version(void) API_AVAILABLE(ios(13.0));
void sec_protocol_options_add_tls_application_protocol(sec_protocol_options_t options, const char *application_protocol) API_AVAILABLE(ios(12.0));
void sec_protocol_options_set_tls_server_name(sec_protocol_options_t options, const char *server_name) API_AVAILABLE(ios(12.0));
void sec_protocol_options_set_tls_tickets_enabled(sec_protocol_options_t options, bool tickets_enabled) API_AVAILABLE(ios(12.0));
void sec_protocol_options_set_tls_resumption_enabled(sec_protocol_options_t options, bool resumption_enabled) API_AVAILABLE(ios(12.0));
void sec_protocol_options_set_tls_false_start_enabled(sec_protocol_options_t options, bool false_start_enabled) API_AVAILABLE(ios(12.0));
void sec_protocol_options_set_tls_ocsp_enabled(sec_protocol_options_t options, bool ocsp_enabled) API_AVAILABLE(ios(12.0));
void sec_protocol_options_set_tls_sct_enabled(sec_protocol_options_t options, bool sct_enabled) API_AVAILABLE(ios(12.0));
void sec_protocol_options_set_tls_renegotiation_enabled(sec_protocol_options_t options, bool renegotiation_enabled) API_AVAILABLE(ios(12.0));
void sec_protocol_options_set_peer_authentication_required(sec_protocol_options_t options, bool peer_authentication_required) API_AVAILABLE(ios(12.0));
void sec_protocol_options_set_peer_authentication_optional(sec_protocol_options_t options, bool peer_authentication_optional) API_AVAILABLE(ios(15.0));
void sec_protocol_options_add_pre_shared_key(sec_protocol_options_t options, dispatch_data_t psk, dispatch_data_t psk_identity) API_AVAILABLE(ios(12.0));
void sec_protocol_options_set_tls_pre_shared_key_identity_hint(sec_protocol_options_t options, dispatch_data_t psk_identity_hint) API_AVAILABLE(ios(13.0));

typedef void (^sec_protocol_pre_shared_key_selection_complete_t)(_Nullable dispatch_data_t psk_identity);
typedef void (^sec_protocol_pre_shared_key_selection_t)(sec_protocol_metadata_t metadata, _Nullable dispatch_data_t psk_identity_hint, sec_protocol_pre_shared_key_selection_complete_t complete);
void sec_protocol_options_set_pre_shared_key_selection_block(sec_protocol_options_t options, sec_protocol_pre_shared_key_selection_t psk_selection_block, dispatch_queue_t psk_selection_queue) API_AVAILABLE(ios(13.0));

typedef void (^sec_protocol_key_update_complete_t)(void);
typedef void (^sec_protocol_key_update_t)(sec_protocol_metadata_t metadata, sec_protocol_key_update_complete_t complete);
void sec_protocol_options_set_key_update_block(sec_protocol_options_t options, sec_protocol_key_update_t key_update_block, dispatch_queue_t key_update_queue) API_AVAILABLE(ios(12.0));

typedef void (^sec_protocol_challenge_complete_t)(_Nullable sec_identity_t identity);
typedef void (^sec_protocol_challenge_t)(sec_protocol_metadata_t metadata, sec_protocol_challenge_complete_t complete);
void sec_protocol_options_set_challenge_block(sec_protocol_options_t options, sec_protocol_challenge_t challenge_block, dispatch_queue_t challenge_queue) API_AVAILABLE(ios(12.0));

typedef void (^sec_protocol_verify_complete_t)(bool result);
typedef void (^sec_protocol_verify_t)(sec_protocol_metadata_t metadata, sec_trust_t trust_ref, sec_protocol_verify_complete_t complete);
void sec_protocol_options_set_verify_block(sec_protocol_options_t options, sec_protocol_verify_t verify_block, dispatch_queue_t verify_block_queue) API_AVAILABLE(ios(12.0));
__END_DECLS
CF_ASSUME_NONNULL_END
#endif
