use rsip::{
    common::uri::{Param, Scheme, Uri, UriWithParams, UriWithParamsList},
    headers::typed::{tokenizers::UriWithParamsListTokenizer, RecordRoute},
};
use std::convert::TryInto;
use testing_utils::Randomize;

validate_typed_header_trait!(RecordRoute);

mod display {
    use super::*;

    #[test]
    fn display1() {
        let uri_with_params_list = UriWithParamsList::random();
        assert_eq!(
            RecordRoute(uri_with_params_list.clone()).to_string(),
            uri_with_params_list.to_string()
        );
    }

    #[test]
    fn display2() {
        let uri_with_params_list = vec![
            UriWithParams {
                uri: Uri {
                    scheme: Some(Scheme::Sip),
                    host_with_port: "server10.biloxi.com".try_into().unwrap(),
                    params: vec![Param::Lr],
                    ..Default::default()
                },
                ..Default::default()
            },
            UriWithParams {
                uri: Uri {
                    scheme: Some(Scheme::Sip),
                    host_with_port: "bigbox3.site3.atlanta.com".try_into().unwrap(),
                    params: vec![Param::Lr],
                    ..Default::default()
                },
                ..Default::default()
            },
        ]
        .into();

        assert_eq!(
            RecordRoute(uri_with_params_list).to_string(),
            "<sip:server10.biloxi.com;lr>,<sip:bigbox3.site3.atlanta.com;lr>"
        );
    }
}

mod param_values_with_colons {
    use super::*;
    use rsip::common::uri::param::{OtherParam, OtherParamValue};

    /// Kamailio encodes internal routing info in Record-Route URI parameters
    /// using values that contain SIP URIs (e.g. du=sip:host:port).
    /// The colon must be preserved per RFC 3261 §25.1 (param-unreserved).
    #[test]
    fn kamailio_du_param_round_trip() -> Result<(), rsip::Error> {
        let input = "<sip:82.202.218.130;lr=on;ftag=d4nwJ0jF;du=sip:95.143.188.49:5060;did=893.d6d1>";
        let tokenizer = UriWithParamsListTokenizer::tokenize(input).unwrap().1;
        let record_route: RecordRoute = tokenizer.try_into()?;
        let uris = record_route.uris();

        assert_eq!(uris.len(), 1);
        let uri = &uris[0];

        // Verify all params are preserved, including du with colons
        assert_eq!(
            uri.uri.params,
            vec![
                Param::Other(OtherParam::from("lr"), Some(OtherParamValue::from("on"))),
                Param::Other(OtherParam::from("ftag"), Some(OtherParamValue::from("d4nwJ0jF"))),
                Param::Other(
                    OtherParam::from("du"),
                    Some(OtherParamValue::from("sip:95.143.188.49:5060"))
                ),
                Param::Other(OtherParam::from("did"), Some(OtherParamValue::from("893.d6d1"))),
            ]
        );

        // Verify round-trip preserves the full value
        // UriWithParams::Display already wraps in angle brackets
        let output = uri.to_string();
        assert_eq!(output, input);

        Ok(())
    }

    #[test]
    fn param_value_with_slashes_and_colons() -> Result<(), rsip::Error> {
        let input = "<sip:proxy.example.com;lr;dest=sip:10.0.0.1:5080/udp>";
        let tokenizer = UriWithParamsListTokenizer::tokenize(input).unwrap().1;
        let record_route: RecordRoute = tokenizer.try_into()?;
        let uri = &record_route.uris()[0];

        let dest_param = uri.uri.params.iter().find(|p| {
            matches!(p, Param::Other(name, _) if name.to_string() == "dest")
        });
        assert!(dest_param.is_some());
        if let Some(Param::Other(_, Some(val))) = dest_param {
            assert_eq!(val.to_string(), "sip:10.0.0.1:5080/udp");
        }

        Ok(())
    }
}

mod try_from_tokenizer {
    use super::*;

    #[test]
    fn try_from_1() -> Result<(), rsip::Error> {
        let uri_with_params_list = UriWithParamsList::random();
        let uri_with_params_list_raw = uri_with_params_list.to_string();
        let tokenizer = UriWithParamsListTokenizer::tokenize(&uri_with_params_list_raw)
            .unwrap()
            .1;

        assert_eq!(tokenizer.try_into(), Ok(RecordRoute(uri_with_params_list)));

        Ok(())
    }

    #[test]
    fn try_from_2() -> Result<(), rsip::Error> {
        let uris = "<sip:server10.biloxi.com;lr>,<sip:bigbox3.site3.atlanta.com;lr>";
        let uri_with_params_list = vec![
            UriWithParams {
                uri: Uri {
                    scheme: Some(Scheme::Sip),
                    host_with_port: "server10.biloxi.com".try_into().unwrap(),
                    params: vec![Param::Lr],
                    ..Default::default()
                },
                ..Default::default()
            },
            UriWithParams {
                uri: Uri {
                    scheme: Some(Scheme::Sip),
                    host_with_port: "bigbox3.site3.atlanta.com".try_into().unwrap(),
                    params: vec![Param::Lr],
                    ..Default::default()
                },
                ..Default::default()
            },
        ]
        .into();

        let tokenizer = UriWithParamsListTokenizer::tokenize(&uris).unwrap().1;

        assert_eq!(tokenizer.try_into(), Ok(RecordRoute(uri_with_params_list)));

        Ok(())
    }
}
