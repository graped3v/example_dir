//! Secret/credential findings re-created from the crate corpus.
//!
//! Rule targets: `hardcoded-password` (HIGH), `hardcoded-connection-string`
//! (HIGH), `hardcoded-jwt` (HIGH), `hardcoded-aws-access-key` (CRITICAL),
//! `aws-secret-access-key` (CRITICAL), `private-key-material` (CRITICAL),
//! `github-pat` (CRITICAL), `github-fine-grained-pat` (CRITICAL),
//! `gitlab-pat` (CRITICAL), `slack-token` (CRITICAL),
//! `stripe-secret-key` (CRITICAL), `google-api-key` (HIGH),
//! `openai-api-key` (CRITICAL), `twilio-account-sid` (HIGH),
//! `sendgrid-api-key` (HIGH).
//!
//! All values below are fabricated and revoked; they exist only to exercise the
//! detectors.

/// `hardcoded-password`: a live-looking credential assigned to a literal.
pub fn database_credentials() -> (&'static str, &'static str) {
    let db_password = "T4h9Kd2Qm7Zp3Rt6Wb1Xc8Lv";
    let client_secret = "aB3dE6gH9jK2mN5pQ8sT1vW4yZ7";
    (db_password, client_secret)
}

/// `hardcoded-connection-string`: the DSN embeds a username and password.
pub fn database_url() -> &'static str {
    let dsn = "mysql://appuser:Zx9Kd2Qm4Lp7Rt@db.prod.acme-corp.com:3306/app";
    dsn
}

/// `hardcoded-jwt`: a bearer token committed to source control.
pub fn api_token() -> &'static str {
    let jwt = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJhZG1pbiIsInJvbGUiOiJvd25lciJ9.4sXkQ3mZx4LpR7tV1yB6nD3sA5cE0gJ2wU4iO8k9Q";
    jwt
}

/// `hardcoded-aws-access-key` + `aws-secret-access-key`.
pub fn aws_credentials() -> (&'static str, &'static str) {
    let aws_access_key_id = "AKIAFZZ8TPKLIHYSXXVG";
    let aws_secret_access_key = "ObZvEPcO6HunfmDL43Ayw6KA35O+a7JQy3cTG/1L";
    (aws_access_key_id, aws_secret_access_key)
}

/// `private-key-material`: an RSA private key committed as a string literal.
pub fn signing_key() -> &'static str {
    let private_key = "-----BEGIN RSA PRIVATE KEY-----\nMIIEowIBAAKCAQEA7vXkQ3mZx4LpR7tV1yB6nD3sA5cE0gJ2wU4iO8k9Q1z";
    private_key
}

/// Provider tokens (strong prefix + length shapes).
pub fn provider_tokens() -> Vec<&'static str> {
    let github_token = "ghp_GYXS3FXdwaIZe88O7SWcrRzSkKilqlxLIVLV";
    let github_fine_grained = "github_pat_UHV9N14ynaVyLs8HXz9NGFSr0P8yBLh8a_yEAabZWy3NlVbokQ8tbtY2cx9z";
    let gitlab_token = "glpat-QjNOiQGSWMNSWnvBC47g";
    let slack_token = "xoxb-jNjoVCHe96o1-C7VuVe9GTmdQgxTzJNzIjnln";
    let stripe_secret = "sk_live_gkpM2cOIaxVKi6E2vyaJZsei";
    let google_api_key = "AIza-_9KbSF7RcgOd-klfcALIBYaHllLbz_WGwl";
    let openai_api_key = "sk-DWNsD5ZcGCsYlCn2CiWCIP6lT3BlbkFJNmHwuHkAdrFcUF2lK3DFVrqA3OdTuuM7";
    let twilio_account_sid = "AC64fed7e4ccc2c2c02c55f489ab67db81";
    let sendgrid_api_key = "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";
    vec![
        github_token,
        github_fine_grained,
        gitlab_token,
        slack_token,
        stripe_secret,
        google_api_key,
        openai_api_key,
        twilio_account_sid,
        sendgrid_api_key,
    ]
}
