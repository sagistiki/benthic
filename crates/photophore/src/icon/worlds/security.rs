//! Security and privacy (world 14), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! Shields are the kit's `shield`; people with a badge use the People world's layout.

use super::{arrow_head, clear, icon, person};
use crate::icon::Group::Security;
use crate::icon::geometry::{
    arc, bend, body, cut, dot, fill, line, outline, placed, ring, rrect, soft,
};
use crate::icon::{IconDef, Kind, Part};

type Pt = (f32, f32);

fn of_kind(points: Vec<Pt>, closed: bool, kind: Kind) -> Part {
    Part {
        points,
        closed,
        kind,
    }
}

/// The kit's `shield` outline, without its check.
fn shield_pts() -> Vec<Pt> {
    soft(
        &[
            (0.0, -8.8),
            (7.2, -6.0),
            (7.2, 0.4),
            (5.6, 4.6),
            (0.0, 8.8),
            (-5.6, 4.6),
            (-7.2, 0.4),
            (-7.2, -6.0),
        ],
        2.2,
        true,
    )
}

/// A person with a badge at the bottom right.
fn badged(badge: Vec<Part>) -> Vec<Part> {
    let mut parts = person(0.86, -2.2, -0.8);
    parts.push(clear(ring(5.4, 5.4, 4.8)));
    parts.extend(badge);
    parts
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        icon(
            "shield-x",
            Security,
            &["blocked", "failed check", "denied", "unsafe"],
            vec![
                body(shield_pts()),
                cut(line(&[(-2.6, -2.8), (2.6, 2.4)])),
                cut(line(&[(-2.6, 2.4), (2.6, -2.8)])),
            ],
        ),
        icon(
            "shield-alert",
            Security,
            &["unsafe", "threat", "vulnerability", "risk"],
            vec![
                body(shield_pts()),
                cut(line(&[(0.0, -4.4), (0.0, 0.8)])),
                of_kind(ring(0.0, 3.6, 1.1), true, Kind::CutDot),
            ],
        ),
        icon(
            "fingerprint",
            Security,
            &["biometric", "touch id", "fingerprint"],
            {
                // Nested ridges: arcs over a common centre, each open at the bottom by a different amount.
                let mut parts = Vec::new();
                for (r, from, to) in [
                    (2.2, 180.0, 360.0),
                    (4.6, 160.0, 380.0),
                    (7.0, 150.0, 350.0),
                    (9.2, 195.0, 345.0),
                ] {
                    parts.push(of_kind(arc(0.0, 1.6, r, from, to), false, Kind::Line));
                }
                parts.push(line(&[(-2.2, 1.6), (-2.2, 6.0)]));
                parts.push(line(&[(2.2, 1.6), (2.2, 4.0)]));
                parts
            },
        ),
        icon(
            "face-scan",
            Security,
            &["face id", "face recognition", "detect faces"],
            {
                let mut parts: Vec<Part> =
                    [(1.0_f32, 1.0_f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
                        .iter()
                        .map(|&(sx, sy)| {
                            bend(
                                &[
                                    (8.6 * sx, 3.4 * sy),
                                    (8.6 * sx, 8.6 * sy),
                                    (3.4 * sx, 8.6 * sy),
                                ],
                                2.4,
                            )
                        })
                        .collect();
                parts.push(dot(-2.6, -2.0, 1.2));
                parts.push(dot(2.6, -2.0, 1.2));
                parts.push(of_kind(arc(0.0, 0.4, 3.6, 30.0, 150.0), false, Kind::Line));
                parts
            },
        ),
        icon(
            "seal-check",
            Security,
            &["verified", "official", "approved", "trusted"],
            {
                let rosette: Vec<Pt> = (0..96)
                    .map(|i| {
                        let t = i as f32 / 96.0 * std::f32::consts::TAU;
                        let r = 8.0 + 0.9 * (12.0 * t).cos();
                        (r * t.cos(), r * t.sin())
                    })
                    .collect();
                vec![
                    body(rosette),
                    cut(bend(&[(-3.4, 0.0), (-1.0, 2.4), (3.6, -2.4)], 0.9)),
                ]
            },
        ),
        icon(
            "user-shield",
            Security,
            &["admin", "permissions", "role", "moderator"],
            badged(placed(vec![body(shield_pts())], 0.42, 5.4, 5.4)),
        ),
        icon(
            "password",
            Security,
            &["password", "secret", "pin", "credentials"],
            {
                let mut parts = vec![body(rrect(-9.6, -5.2, 19.2, 10.4, 2.6))];
                for x in [-5.0, 0.0, 5.0] {
                    for deg in [90.0_f32, 30.0, 150.0] {
                        let (s, c) = deg.to_radians().sin_cos();
                        parts.push(cut(line(&[
                            (x - 1.8 * c, -1.8 * s),
                            (x + 1.8 * c, 1.8 * s),
                        ])));
                    }
                }
                parts
            },
        ),
        icon(
            "two-factor",
            Security,
            &["2fa", "otp", "mfa", "authenticator", "code"],
            {
                let mut parts = vec![
                    body(rrect(-8.4, -9.2, 10.4, 17.6, 2.4)),
                    cut(line(&[(-4.6, 5.0), (-1.8, 5.0)])),
                    clear(ring(5.0, 4.6, 5.0)),
                ];
                parts.extend(placed(
                    vec![
                        body(shield_pts()),
                        cut(bend(&[(-3.2, -0.4), (-0.8, 2.0), (3.4, -2.8)], 1.0)),
                    ],
                    0.46,
                    5.0,
                    4.6,
                ));
                parts
            },
        ),
        icon(
            "passkey",
            Security,
            &["passkey", "passwordless", "webauthn"],
            badged(vec![
                outline(ring(3.6, 3.6, 1.9)),
                bend(&[(4.9, 4.9), (8.6, 8.6), (8.6, 6.8)], 0.5),
            ]),
        ),
        icon(
            "incognito",
            Security,
            &["private", "anonymous", "guest", "hidden"],
            vec![
                body(soft(
                    &[(-5.0, -8.6), (5.0, -8.6), (6.6, -3.0), (-6.6, -3.0)],
                    1.2,
                    true,
                )),
                line(&[(-9.4, -1.8), (9.4, -1.8)]),
                outline(ring(-4.4, 4.6, 3.2)),
                outline(ring(4.4, 4.6, 3.2)),
                of_kind(arc(0.0, 4.8, 1.4, 200.0, 340.0), false, Kind::Line),
            ],
        ),
        icon(
            "vault",
            Security,
            &["secrets", "safe", "vault", "keychain"],
            {
                let mut parts = vec![
                    body(rrect(-9.0, -9.0, 18.0, 16.4, 2.6)),
                    of_kind(ring(-1.4, -0.8, 3.8), true, Kind::Cut),
                    of_kind(ring(-1.4, -0.8, 1.0), true, Kind::CutDot),
                    cut(line(&[(5.6, -3.6), (5.6, 2.0)])),
                    line(&[(-6.4, 7.4), (-6.4, 9.0)]),
                    line(&[(6.4, 7.4), (6.4, 9.0)]),
                ];
                for deg in [0.0_f32, 90.0, 180.0, 270.0] {
                    let (s, c) = deg.to_radians().sin_cos();
                    parts.push(cut(line(&[
                        (-1.4 + 3.8 * c, -0.8 + 3.8 * s),
                        (-1.4 + 5.2 * c, -0.8 + 5.2 * s),
                    ])));
                }
                parts
            },
        ),
        icon(
            "cookie",
            Security,
            &["cookie", "consent", "tracking", "privacy"],
            vec![
                body(ring(0.0, 0.0, 8.6)),
                clear(ring(6.4, -5.8, 3.8)),
                of_kind(ring(-3.4, -2.4, 1.2), true, Kind::CutDot),
                of_kind(ring(2.6, 3.2, 1.2), true, Kind::CutDot),
                of_kind(ring(-2.2, 4.0, 1.0), true, Kind::CutDot),
            ],
        ),
        icon(
            "certificate",
            Security,
            &["certificate", "licence", "signed", "ssl"],
            vec![
                body(rrect(-8.8, -9.0, 14.0, 15.6, 2.2)),
                cut(line(&[(-5.6, -5.4), (1.8, -5.4)])),
                cut(line(&[(-5.6, -2.0), (0.0, -2.0)])),
                clear(ring(4.6, 3.8, 4.8)),
                outline(ring(4.6, 3.0, 3.0)),
                line(&[(3.0, 5.6), (2.0, 9.0)]),
                line(&[(6.2, 5.6), (7.2, 9.0)]),
            ],
        ),
        icon(
            "redact",
            Security,
            &["redact", "censor", "hide text", "black out"],
            vec![
                line(&[(-8.6, -6.4), (8.6, -6.4)]),
                fill(rrect(-8.6, -1.8, 17.2, 3.6, 1.2)),
                line(&[(-8.6, 6.4), (3.6, 6.4)]),
            ],
        ),
        icon(
            "lock-reset",
            Security,
            &["reset", "recover", "forgot password"],
            {
                let lock = vec![
                    of_kind(
                        {
                            let mut s = vec![(-4.2, -0.8), (-4.2, -4.4)];
                            s.extend(arc(0.0, -4.4, 4.2, 190.0, 350.0));
                            s.extend([(4.2, -4.4), (4.2, -0.8)]);
                            s
                        },
                        false,
                        Kind::Line,
                    ),
                    body(rrect(-6.8, -0.8, 13.6, 9.6, 2.7)),
                    of_kind(ring(0.0, 3.9, 1.4), true, Kind::CutDot),
                ];
                let mut parts = placed(lock, 0.66, 3.0, 1.4);
                let r = 8.4;
                let (s, c) = 250.0_f32.to_radians().sin_cos();
                parts.push(of_kind(arc(1.0, 0.6, r, 110.0, 248.0), false, Kind::Line));
                parts.push(arrow_head((1.0 + r * c, 0.6 + r * s), (-s, c), 2.2));
                parts
            },
        ),
    ]
}
