use sim::disclosure::{
    FILES, Record,
    Route::{self, *},
    Standing, Trial,
};

#[test]
fn glasshouse_forecasts_replay_every_filing_and_stop_after_three() {
    let mut paths = 0;
    for a in Route::ALL {
        for b in Route::ALL {
            for c in Route::ALL {
                let mut run = Trial::default();
                let mut replay = Trial::default();
                for (i, route) in [a, b, c].into_iter().enumerate() {
                    let before = run.clone();
                    let quote = run.preview(route).unwrap();
                    assert_eq!(run, before);
                    assert_eq!(run.file(route), Some(quote));
                    assert_eq!(replay.file(route), Some(quote));
                    assert!(i + 1 == FILES || !quote.inquiry);
                    assert_eq!(run.balances(), (quote.funds, quote.heat, quote.secrecy));
                }
                assert_eq!(run.file(a), None);
                assert_eq!(run.preview(b), None);
                assert_eq!(run, replay);
                if [a, b, c] == [Pax, Pax, Senate] {
                    assert_eq!(run.balances(), (100, 10, 39));
                } else {
                    assert!(run.balances().0 < 100);
                }
                paths += 1;
            }
        }
    }
    assert_eq!(paths, 125);
}

#[test]
fn pax_lead_cools_one_followup_and_panorama_keeps_its_redacted_story() {
    let mut run = Trial::default();
    let pax = run.file(Pax).unwrap();
    assert_eq!(pax.route.record(), Record::NamedReferral);
    assert_eq!(
        (pax.funds, pax.heat, pax.secrecy, pax.assistance),
        (75, 9, 45, 2)
    );
    assert_eq!(run.report(), Some((5, 1)));
    let story = run.file(Panorama).unwrap();
    assert_eq!(
        story.standing,
        Standing {
            amarant: -3,
            pax: 2,
            panorama: 2,
            senate: 0
        }
    );
    assert_eq!((story.charge, story.cut, story.heat), (25, 0, 10));
    assert_eq!(run.report(), Some((2, 2)));
    assert_eq!(run.preview(Pax).unwrap().assistance, 0);
    let quiet = run.file(Suppress).unwrap();
    assert_eq!(quiet.route.record(), Record::CoverStory);
    assert_eq!(quiet.standing.amarant, -2);
    assert_eq!(run.history()[1].route.record(), Record::RedactedStory);
}

#[test]
fn senate_protection_only_offsets_a_current_cut_and_publicity_rearms_it() {
    let mut run = Trial::default();
    let brief = run.preview(Senate).unwrap();
    assert_eq!(brief.route.record(), Record::SealedBrief);
    assert_eq!((brief.stipend, brief.cut, brief.funds), (10, 0, 85));
    let public = run.file(Publish).unwrap();
    assert_eq!(public.route.record(), Record::PublicTestimony);
    assert_eq!(
        (public.fee, public.cut, public.heat, public.secrecy),
        (20, 60, 11, 39)
    );
    let protected = run.preview(Senate).unwrap();
    assert_eq!(
        (protected.fee, protected.stipend, protected.cut),
        (10, 10, 30)
    );
    assert_eq!(
        protected.standing,
        Standing {
            amarant: -3,
            pax: 0,
            panorama: -2,
            senate: 1
        }
    );
    assert_eq!(run.file(Publish).unwrap().cut, 60);
    let end = run.file(Publish).unwrap();
    assert!(end.inquiry);
    assert_eq!((end.cut, end.heat, end.secrecy, end.funds), (0, 20, 21, 0));
}

#[test]
fn repeated_routes_match_the_trial_guide() {
    for (route, expected) in [
        (Suppress, (-20, 11, 48)),
        (Pax, (90, 10, 39)),
        (Panorama, (30, 14, 39)),
        (Senate, (90, 14, 39)),
        (Publish, (0, 20, 21)),
    ] {
        let mut run = Trial::default();
        for _ in 0..FILES {
            run.file(route).unwrap();
        }
        assert_eq!(run.balances(), expected);
    }
}
