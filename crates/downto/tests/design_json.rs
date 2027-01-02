//! The JSON form of every part of the format (DS-1). The unit is built by
//! hand, with every table and every variant, so the form of the parts the
//! tool does not emit yet is fixed too.
use downto::SourceId;
use downto::api::DesignReport;
use downto::base::Name;
use downto::design::*;
use downto::dump;
use std::sync::Arc;

fn name(s: &str) -> Name {
    Name::new(s)
}

const AT: SpanId = SpanId(0);

fn known<T>(x: T) -> Known<T> {
    Known::Known(x)
}

fn unknown<T>() -> Known<T> {
    Known::Unknown(UnknownId(0))
}

fn e(id: u32) -> ExprId {
    ExprId(id)
}

fn range() -> Range {
    Range {
        left: 3,
        direction: Direction::Downto,
        right: 0,
    }
}

fn bounds() -> DynamicRange {
    DynamicRange::Bounds {
        left: e(0),
        direction: Direction::To,
        right: e(1),
    }
}

fn attribute_range() -> DynamicRange {
    DynamicRange::Attribute {
        prefix: e(0),
        dimension: 0,
        reverse: true,
    }
}

fn integer(i: i64) -> Known<Value> {
    known(Value::Integer(i))
}

/// The JSON of a design whose one unit is `unit`.
fn json(unit: Unit) -> String {
    let span = SourceSpan {
        file: 0,
        start: 1,
        end: 2,
    };
    let explanation = Explanation {
        reason: Reason::Error,
        code: "DT0206",
        message: "say \"why\"".into(),
        span,
    };
    let explanations = unit.unknowns.iter().map(|_| explanation.clone()).collect();
    let children = unit.instances.iter().map(|_| UnitId(0)).collect();
    dump::design_json(&DesignReport {
        design: Design {
            files: vec![File {
                id: SourceId(7),
                path: "a.vhd".into(),
                library: name("work"),
            }],
            configuration: Some(name("cfg")),
            units: vec![DesignUnit {
                unit: Arc::new(unit),
                spans: vec![span],
                explanations,
                children,
            }],
            top: Some(UnitId(0)),
        },
        diagnostics: Vec::new(),
    })
}

fn empty() -> Unit {
    Unit {
        library: name("work"),
        entity: name("top"),
        architecture: name("rtl"),
        entity_span: AT,
        architecture_span: AT,
        declarations: vec![],
        types: vec![],
        unknowns: vec![],
        generics: vec![],
        ports: vec![],
        objects: vec![],
        globals: vec![],
        regions: vec![],
        instances: vec![],
        processes: vec![],
        subprograms: vec![],
        exprs: vec![],
        stmts: vec![],
        attributes: vec![],
        pending: vec![],
    }
}

/// The member `table` of the unit in the JSON of `unit`, an item per line.
#[track_caller]
fn check<T>(unit: Unit, table: &str, items: &[T], expected: &str) {
    let text = json(unit);
    let expected: Vec<&str> = expected.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    assert_eq!(items.len(), expected.len(), "a line per item");
    let member = format!("\"{table}\":[{}]", expected.join(","));
    assert!(text.contains(&member), "{member}\nis not in\n{text}");
}

macro_rules! table {
    ($table:ident = $items:expr, $expected:literal) => {{
        let items = $items;
        let unit = Unit {
            $table: items.clone(),
            ..empty()
        };
        check(unit, stringify!($table), &items, $expected);
    }};
}

/// A complete unit with nothing in it has every table as an empty list; one
/// whose parts are pending has `null` for the tables of those parts.
#[test]
fn a_table_is_null_while_its_part_is_pending() {
    let head = concat!(
        r#"{"format":"downto-design","version":6,"files":[{"path":"a.vhd","library":"work"}],"#,
        r#""configuration":"cfg","top":0,"units":[{"library":"work","entity":"top","#,
        r#""architecture":"rtl","entity_span":[0,1,2],"architecture_span":[0,1,2],"#,
        r#""declarations":[],"types":[],"unknowns":[],"generics":[],"ports":[],"objects":[],"#,
    );
    let complete = concat!(
        r#""globals":[],"regions":[],"instances":[],"children":[],"processes":[],"#,
        r#""subprograms":[],"exprs":[],"stmts":[],"attributes":[],"pending":[]}]}"#,
    );
    assert_eq!(json(empty()), format!("{head}{complete}\n"));
    let pending = concat!(
        r#""globals":null,"regions":[],"instances":null,"children":null,"processes":null,"#,
        r#""subprograms":null,"exprs":null,"stmts":null,"attributes":null,"#,
        r#""pending":["port_defaults","declared_objects","regions","instances","processes","#,
        r#""subprograms","attributes"]}]}"#,
    );
    let mut unit = empty();
    unit.pending = vec![
        Part::PortDefaults,
        Part::DeclaredObjects,
        Part::Regions,
        Part::Instances,
        Part::Processes,
        Part::Subprograms,
        Part::Attributes,
    ];
    assert!(!unit.is_complete() && empty().is_complete());
    assert_eq!(json(unit), format!("{head}{pending}\n"));
}

#[test]
fn declarations_and_types_have_a_json_form() {
    let declaration = |path, uninstantiated| Declaration {
        library: name("lib"),
        path,
        uninstantiated,
        span: AT,
    };
    let overload = |s, signature, homograph| Segment::Name {
        name: name(s),
        signature,
        homograph,
    };
    let step = |s| overload(s, None, 0);
    let signature = Signature::Types {
        parameters: vec![
            SignatureType::Declared(DeclarationId(0)),
            SignatureType::Generic(vec![name("v"), name("t")]),
        ],
        result: None,
    };
    table!(
        declarations = vec![
            declaration(vec![step("p"), Segment::Body, overload("f", Some(signature), 0)], None),
            declaration(vec![overload("f", Some(Signature::Unknown), 2)], None),
            declaration(
                vec![step("e"), Segment::Architecture(name("rtl")), Segment::Unlabelled(1)],
                Some(DeclarationId(0))
            ),
            declaration(
                vec![
                    Segment::Alternative {
                        label: Some(name("wide")),
                        position: 0,
                    },
                    Segment::Alternative {
                        label: None,
                        position: 1,
                    },
                ],
                None
            ),
        ],
        r#"
        {"library":"lib","path":[{"name":{"name":"p","signature":null,"homograph":0}},"body",{"name":{"name":"f","signature":{"types":{"parameters":[{"declared":0},{"generic":["v","t"]}],"result":null}},"homograph":0}}],"uninstantiated":null,"span":[0,1,2]}
        {"library":"lib","path":[{"name":{"name":"f","signature":"unknown","homograph":2}}],"uninstantiated":null,"span":[0,1,2]}
        {"library":"lib","path":[{"name":{"name":"e","signature":null,"homograph":0}},{"architecture":"rtl"},{"unlabelled":1}],"uninstantiated":0,"span":[0,1,2]}
        {"library":"lib","path":[{"alternative":{"label":"wide","position":0}},{"alternative":{"label":null,"position":1}}],"uninstantiated":null,"span":[0,1,2]}
        "#
    );
    table!(
        unknowns = vec![Unknown {
            what: "the subtype of port d".into(),
            span: AT
        }],
        r#"{"what":"the subtype of port d","span":[0,1,2],"explanation":{"reason":"error","code":"DT0206","message":"say \"why\"","span":[0,1,2]}}"#
    );
    let ty = |kind| Type {
        base: BaseType::Declared(DeclarationId(0)),
        mark: Some(DeclarationId(1)),
        kind,
    };
    let index = |range| Index {
        ty: TypeId(0),
        range,
    };
    table!(
        types = vec![
            Type {
                base: BaseType::UniversalInteger,
                mark: None,
                kind: TypeKind::Integer {
                    range: Bounds::Static(range())
                },
            },
            Type {
                base: BaseType::UniversalReal,
                mark: None,
                kind: TypeKind::Floating {
                    range: Bounds::Static(Range {
                        left: Real::new(-0.0),
                        direction: Direction::To,
                        right: Real::new(0.1),
                    })
                },
            },
            ty(TypeKind::Enumeration {
                literals: vec![name("'\"'"), name("idle")],
                range: Bounds::Dynamic(bounds()),
            }),
            ty(TypeKind::Physical {
                units: vec![
                    PhysicalUnit {
                        name: name("fs"),
                        position: known(1)
                    },
                    PhysicalUnit {
                        name: name("ps"),
                        position: unknown()
                    },
                ],
                range: Bounds::Dynamic(attribute_range()),
            }),
            ty(TypeKind::Array {
                indexes: vec![
                    index(IndexRange::Static(range())),
                    index(IndexRange::Dynamic(bounds())),
                    index(IndexRange::Open),
                    index(IndexRange::Unknown(UnknownId(0))),
                ],
                element: TypeId(1),
            }),
            ty(TypeKind::Record {
                fields: vec![Field {
                    name: name("tag"),
                    ty: TypeId(0)
                }]
            }),
            ty(TypeKind::Access {
                designated: known(TypeId(0))
            }),
            ty(TypeKind::File { of: unknown() }),
            ty(TypeKind::Protected),
        ],
        r#"
        {"base":"universal_integer","mark":null,"kind":{"integer":{"range":{"static":[3,"downto",0]}}}}
        {"base":"universal_real","mark":null,"kind":{"floating":{"range":{"static":["0.0","to","0.1"]}}}}
        {"base":{"declared":0},"mark":1,"kind":{"enumeration":{"literals":["'\"'","idle"],"range":{"dynamic":{"bounds":{"left":0,"direction":"to","right":1}}}}}}
        {"base":{"declared":0},"mark":1,"kind":{"physical":{"units":[{"name":"fs","position":1},{"name":"ps","position":{"unknown":0}}],"range":{"dynamic":{"attribute":{"prefix":0,"dimension":0,"reverse":true}}}}}}
        {"base":{"declared":0},"mark":1,"kind":{"array":{"indexes":[{"type":0,"range":{"static":[3,"downto",0]}},{"type":0,"range":{"dynamic":{"bounds":{"left":0,"direction":"to","right":1}}}},{"type":0,"range":"open"},{"type":0,"range":{"unknown":0}}],"element":1}}}
        {"base":{"declared":0},"mark":1,"kind":{"record":{"fields":[{"name":"tag","type":0}]}}}
        {"base":{"declared":0},"mark":1,"kind":{"access":{"designated":0}}}
        {"base":{"declared":0},"mark":1,"kind":{"file":{"of":{"unknown":0}}}}
        {"base":{"declared":0},"mark":1,"kind":"protected"}
        "#
    );
}

#[test]
fn objects_and_values_have_a_json_form() {
    table!(
        generics = [
            GenericKind::Constant(ObjectId(0)),
            GenericKind::Type(known(TypeId(0))),
            GenericKind::Subprogram(known(SubprogramActual::Declared(DeclarationId(0)))),
            GenericKind::Subprogram(known(SubprogramActual::Predefined {
                of: BaseType::Declared(DeclarationId(1)),
                operation: Operation::Binary(BinaryOp::Eq),
            })),
            GenericKind::Subprogram(unknown()),
            GenericKind::Package(known(PackageActual::Library(DeclarationId(0)))),
            GenericKind::Package(known(PackageActual::Local {
                package: DeclarationId(1),
                generics: vec![Generic {
                    name: name("n"),
                    kind: GenericKind::Constant(ObjectId(2)),
                    span: AT,
                }],
            })),
        ]
        .map(|kind| Generic {
            name: name("g"),
            kind,
            span: AT
        })
        .to_vec(),
        r#"
        {"name":"g","kind":{"constant":0},"span":[0,1,2]}
        {"name":"g","kind":{"type":0},"span":[0,1,2]}
        {"name":"g","kind":{"subprogram":{"declared":0}},"span":[0,1,2]}
        {"name":"g","kind":{"subprogram":{"predefined":{"of":{"declared":1},"operation":{"binary":"eq"}}}},"span":[0,1,2]}
        {"name":"g","kind":{"subprogram":{"unknown":0}},"span":[0,1,2]}
        {"name":"g","kind":{"package":{"library":0}},"span":[0,1,2]}
        {"name":"g","kind":{"package":{"local":{"package":1,"generics":[{"name":"n","kind":{"constant":2},"span":[0,1,2]}]}}},"span":[0,1,2]}
        "#
    );
    table!(
        ports = [Mode::In, Mode::Out, Mode::Inout, Mode::Buffer, Mode::Linkage]
            .map(|mode| Port {
                object: ObjectId(1),
                mode
            })
            .to_vec(),
        r#"
        {"object":1,"mode":"in"}
        {"object":1,"mode":"out"}
        {"object":1,"mode":"inout"}
        {"object":1,"mode":"buffer"}
        {"object":1,"mode":"linkage"}
        "#
    );
    let object = |kind, init| Object {
        name: name("o"),
        kind,
        ty: known(TypeId(0)),
        init,
        region: RegionId(0),
        package: None,
        span: AT,
    };
    let array = |elements| {
        Some(Init::Value(known(Value::Array(ArrayValue {
            ranges: vec![range()],
            elements,
        }))))
    };
    let real = Real::new(1.5);
    table!(
        objects = vec![
            object(
                ObjectKind::Port {
                    resolution: Resolution::Unresolved
                },
                None
            ),
            object(
                ObjectKind::Signal {
                    resolution: Resolution::Fields(vec![
                        Resolution::Function(DeclarationId(0)),
                        Resolution::Elements(Box::new(Resolution::Unknown(UnknownId(0)))),
                    ]),
                    guarded: Some(SignalKind::Bus),
                },
                array(Elements::Positions(vec![0, 1])),
            ),
            object(
                ObjectKind::Signal {
                    resolution: Resolution::Unresolved,
                    guarded: Some(SignalKind::Register),
                },
                array(Elements::Integers(vec![i64::MIN, i64::MAX])),
            ),
            object(ObjectKind::Constant, array(Elements::Reals(vec![real]))),
            object(
                ObjectKind::Variable { shared: false },
                array(Elements::Values(vec![
                    Value::Record(vec![Value::Integer(1), Value::Real(real)]),
                    Value::Null,
                ])),
            ),
            object(ObjectKind::LoopParameter, Some(Init::Value(unknown()))),
            object(ObjectKind::Parameter, Some(Init::Expr(e(4)))),
            object(ObjectKind::Bound, Some(Init::Expr(e(4)))),
            Object {
                package: Some(DeclarationId(1)),
                ..object(ObjectKind::File { open: None }, None)
            },
            object(
                ObjectKind::File {
                    open: Some(FileOpen {
                        logical_name: e(0),
                        kind: Some(e(1))
                    })
                },
                None
            ),
        ],
        r#"
        {"name":"o","kind":{"port":{"resolution":"unresolved"}},"type":0,"init":null,"region":0,"package":null,"span":[0,1,2]}
        {"name":"o","kind":{"signal":{"resolution":{"fields":[{"function":0},{"elements":{"unknown":0}}]},"guarded":"bus"}},"type":0,"init":{"value":{"array":{"ranges":[[3,"downto",0]],"elements":[0,1]}}},"region":0,"package":null,"span":[0,1,2]}
        {"name":"o","kind":{"signal":{"resolution":"unresolved","guarded":"register"}},"type":0,"init":{"value":{"array":{"ranges":[[3,"downto",0]],"elements":[-9223372036854775808,9223372036854775807]}}},"region":0,"package":null,"span":[0,1,2]}
        {"name":"o","kind":"constant","type":0,"init":{"value":{"array":{"ranges":[[3,"downto",0]],"elements":[{"real":"1.5"}]}}},"region":0,"package":null,"span":[0,1,2]}
        {"name":"o","kind":{"variable":{"shared":false}},"type":0,"init":{"value":{"array":{"ranges":[[3,"downto",0]],"elements":[{"record":[1,{"real":"1.5"}]},"null"]}}},"region":0,"package":null,"span":[0,1,2]}
        {"name":"o","kind":"loop_parameter","type":0,"init":{"value":{"unknown":0}},"region":0,"package":null,"span":[0,1,2]}
        {"name":"o","kind":"parameter","type":0,"init":{"expr":4},"region":0,"package":null,"span":[0,1,2]}
        {"name":"o","kind":"bound","type":0,"init":{"expr":4},"region":0,"package":null,"span":[0,1,2]}
        {"name":"o","kind":{"file":{"open":null}},"type":0,"init":null,"region":0,"package":1,"span":[0,1,2]}
        {"name":"o","kind":{"file":{"open":{"logical_name":0,"kind":1}}},"type":0,"init":null,"region":0,"package":null,"span":[0,1,2]}
        "#
    );
    let global = |origin, init| Global {
        origin,
        kind: ObjectKind::Constant,
        ty: known(TypeId(0)),
        init,
        span: AT,
    };
    table!(
        globals = vec![
            global(
                GlobalOrigin::Package(DeclarationId(0)),
                Some(Init::Value(integer(4)))
            ),
            global(GlobalOrigin::External(known(":top:u:s".into())), None),
        ],
        r#"
        {"origin":{"package":0},"kind":"constant","type":0,"init":{"value":4},"span":[0,1,2]}
        {"origin":{"external":":top:u:s"},"kind":"constant","type":0,"init":null,"span":[0,1,2]}
        "#
    );
}

#[test]
fn the_structure_has_a_json_form() {
    let region = |kind| Region {
        parent: Some(RegionId(0)),
        label: Some(name("b")),
        kind,
        undeclared: Some(UnknownId(1)),
        span: AT,
    };
    let connection = Connection {
        port: 0,
        part: vec![
            Selector::Index(vec![1, -2]),
            Selector::Slice(range()),
            Selector::Field(1),
        ],
        conversions: vec![
            Conversion::Type(TypeId(0)),
            Conversion::Function(Callee::Unknown(UnknownId(0))),
        ],
        actual: Some(e(0)),
    };
    let open = Connection {
        port: 1,
        part: vec![],
        conversions: vec![],
        actual: None,
    };
    table!(
        regions = vec![
            Region {
                parent: None,
                label: None,
                kind: RegionKind::DesignEntity,
                undeclared: None,
                span: AT
            },
            region(RegionKind::Block {
                guard: Some(Guard {
                    signal: ObjectId(1),
                    condition: e(0),
                }),
                generics: vec![],
                ports: vec![Port {
                    object: ObjectId(0),
                    mode: Mode::In
                }],
                connections: vec![open.clone()],
            }),
            region(RegionKind::ForGenerate {
                parameter: ObjectId(0)
            }),
            region(RegionKind::Alternative {
                label: None,
                position: 1
            }),
            region(RegionKind::Unknown(UnknownId(0))),
        ],
        r#"
        {"parent":null,"label":null,"kind":"design_entity","undeclared":null,"span":[0,1,2]}
        {"parent":0,"label":"b","kind":{"block":{"guard":{"signal":1,"condition":0},"generics":[],"ports":[{"object":0,"mode":"in"}],"connections":[{"port":1,"part":[],"conversions":[],"actual":null}]}},"undeclared":1,"span":[0,1,2]}
        {"parent":0,"label":"b","kind":{"for_generate":{"parameter":0}},"undeclared":1,"span":[0,1,2]}
        {"parent":0,"label":"b","kind":{"alternative":{"label":null,"position":1}},"undeclared":1,"span":[0,1,2]}
        {"parent":0,"label":"b","kind":{"unknown":0},"undeclared":1,"span":[0,1,2]}
        "#
    );
    let instance = |binding, connections| Instance {
        label: name("u"),
        region: RegionId(0),
        binding,
        connections,
        span: AT,
    };
    table!(
        instances = vec![
            instance(
                Binding::Unit {
                    unit: ChildId(0),
                    component: Some(DeclarationId(0)),
                    configuration: None,
                },
                vec![connection, open],
            ),
            instance(
                Binding::BlackBox {
                    component: DeclarationId(0),
                    generics: [
                        BlackBoxGenericKind::Constant {
                            ty: known(TypeId(0)),
                            value: integer(1),
                        },
                        BlackBoxGenericKind::Type(known(TypeId(0))),
                        BlackBoxGenericKind::Subprogram(unknown()),
                        BlackBoxGenericKind::Package(known(DeclarationId(1))),
                    ]
                    .map(|kind| BlackBoxGeneric {
                        name: name("g"),
                        kind,
                        span: AT,
                    })
                    .to_vec(),
                    ports: vec![BlackBoxPort {
                        name: name("p"),
                        mode: Mode::Out,
                        ty: unknown(),
                        default: Some(integer(0)),
                        span: AT,
                    }],
                },
                vec![],
            ),
            instance(Binding::Unknown(UnknownId(0)), vec![]),
        ],
        r#"
        {"label":"u","region":0,"binding":{"unit":{"unit":0,"component":0,"configuration":null}},"connections":[{"port":0,"part":[{"index":[1,-2]},{"slice":[3,"downto",0]},{"field":1}],"conversions":[{"type":0},{"function":{"unknown":0}}],"actual":0},{"port":1,"part":[],"conversions":[],"actual":null}],"span":[0,1,2]}
        {"label":"u","region":0,"binding":{"black_box":{"component":0,"generics":[{"name":"g","kind":{"constant":{"type":0,"value":1}},"span":[0,1,2]},{"name":"g","kind":{"type":0},"span":[0,1,2]},{"name":"g","kind":{"subprogram":{"unknown":0}},"span":[0,1,2]},{"name":"g","kind":{"package":1},"span":[0,1,2]}],"ports":[{"name":"p","mode":"out","type":{"unknown":0},"default":0,"span":[0,1,2]}]}},"connections":[],"span":[0,1,2]}
        {"label":"u","region":0,"binding":{"unknown":0},"connections":[],"span":[0,1,2]}
        "#
    );
    let mut attributed = vec![
        Attributed::Entity,
        Attributed::Architecture,
        Attributed::Object(ObjectId(0)),
        Attributed::Instance(InstanceId(0)),
        Attributed::Process(ProcessId(0)),
        Attributed::Region(RegionId(0)),
        Attributed::Statement(StmtId(0)),
    ];
    attributed.push(Attributed::Declaration(DeclarationId(1)));
    let attribute = |of| Attribute {
        declaration: DeclarationId(0),
        of,
        ty: known(TypeId(0)),
        value: integer(1),
        span: AT,
    };
    table!(
        attributes = attributed.iter().map(|a| attribute(*a)).collect::<Vec<_>>(),
        r#"
        {"declaration":0,"of":"entity","type":0,"value":1,"span":[0,1,2]}
        {"declaration":0,"of":"architecture","type":0,"value":1,"span":[0,1,2]}
        {"declaration":0,"of":{"object":0},"type":0,"value":1,"span":[0,1,2]}
        {"declaration":0,"of":{"instance":0},"type":0,"value":1,"span":[0,1,2]}
        {"declaration":0,"of":{"process":0},"type":0,"value":1,"span":[0,1,2]}
        {"declaration":0,"of":{"region":0},"type":0,"value":1,"span":[0,1,2]}
        {"declaration":0,"of":{"statement":0},"type":0,"value":1,"span":[0,1,2]}
        {"declaration":0,"of":{"declaration":1},"type":0,"value":1,"span":[0,1,2]}
        "#
    );
}

#[test]
fn processes_and_subprograms_have_a_json_form() {
    let process = |origin, sensitivity, also| Process {
        label: None,
        region: RegionId(0),
        origin,
        postponed: false,
        sensitivity,
        also,
        locals: vec![ObjectId(0)],
        body: vec![StmtId(0)],
        span: AT,
    };
    table!(
        processes = vec![
            process(ProcessOrigin::Process, Sensitivity::None, vec![]),
            process(ProcessOrigin::Assignment, Sensitivity::Inferred(vec![e(0)]), vec![e(1)]),
            process(ProcessOrigin::Call, Sensitivity::List(vec![e(0), e(1)]), vec![]),
            process(ProcessOrigin::Assertion, Sensitivity::None, vec![]),
        ],
        r#"
        {"label":null,"region":0,"origin":"process","postponed":false,"sensitivity":"none","also":[],"locals":[0],"body":[0],"span":[0,1,2]}
        {"label":null,"region":0,"origin":"assignment","postponed":false,"sensitivity":{"inferred":[0]},"also":[1],"locals":[0],"body":[0],"span":[0,1,2]}
        {"label":null,"region":0,"origin":"call","postponed":false,"sensitivity":{"list":[0,1]},"also":[],"locals":[0],"body":[0],"span":[0,1,2]}
        {"label":null,"region":0,"origin":"assertion","postponed":false,"sensitivity":"none","also":[],"locals":[0],"body":[0],"span":[0,1,2]}
        "#
    );
    let subprogram = |within, kind, parameters, body| Subprogram {
        declaration: DeclarationId(0),
        within,
        kind,
        parameters,
        locals: vec![],
        body,
        span: AT,
    };
    let parameter = |class, mode, value| Parameter {
        object: ObjectId(0),
        class,
        mode,
        value,
    };
    table!(
        subprograms = vec![
            subprogram(
                None,
                SubprogramKind::Function {
                    pure: true,
                    result: known(TypeId(0))
                },
                vec![parameter(
                    ParameterClass::Constant,
                    Some(Mode::In),
                    Some(Value::Integer(8))
                )],
                Body::Statements(vec![StmtId(0)]),
            ),
            subprogram(
                Some(Scope::Region(RegionId(0))),
                SubprogramKind::Procedure,
                vec![
                    parameter(ParameterClass::Signal, Some(Mode::Out), None),
                    parameter(ParameterClass::Variable, Some(Mode::Inout), None),
                    parameter(ParameterClass::File, None, None),
                ],
                Body::Foreign("lib f".into()),
            ),
            subprogram(
                Some(Scope::Process(ProcessId(0))),
                SubprogramKind::Procedure,
                vec![],
                Body::Unknown(UnknownId(0)),
            ),
            subprogram(
                Some(Scope::Subprogram(SubprogramId(0))),
                SubprogramKind::Procedure,
                vec![],
                Body::Statements(vec![]),
            ),
        ],
        r#"
        {"declaration":0,"within":null,"kind":{"function":{"pure":true,"result":0}},"parameters":[{"object":0,"class":"constant","mode":"in","value":8}],"locals":[],"body":{"statements":[0]},"span":[0,1,2]}
        {"declaration":0,"within":{"region":0},"kind":"procedure","parameters":[{"object":0,"class":"signal","mode":"out","value":null},{"object":0,"class":"variable","mode":"inout","value":null},{"object":0,"class":"file","mode":null,"value":null}],"locals":[],"body":{"foreign":"lib f"},"span":[0,1,2]}
        {"declaration":0,"within":{"process":0},"kind":"procedure","parameters":[],"locals":[],"body":{"unknown":0},"span":[0,1,2]}
        {"declaration":0,"within":{"subprogram":0},"kind":"procedure","parameters":[],"locals":[],"body":{"statements":[]},"span":[0,1,2]}
        "#
    );
}

#[test]
fn statements_have_a_json_form() {
    let call = Call {
        callee: Callee::Subprogram(SubprogramId(0)),
        object: Some(e(0)),
        arguments: vec![Some(e(1)), None],
    };
    let kinds = vec![
        StmtKind::Null,
        StmtKind::Wait {
            on: vec![e(0)],
            also: vec![e(1)],
            until: None,
            timeout: Some(e(1)),
        },
        StmtKind::Assert {
            condition: e(0),
            report: None,
            severity: Some(e(1)),
        },
        StmtKind::Report {
            message: e(0),
            severity: None,
        },
        StmtKind::SignalAssign {
            target: e(0),
            delay: Delay::Transport,
            waveform: vec![WaveformElement {
                value: Some(e(1)),
                after: None,
            }],
        },
        StmtKind::SignalAssign {
            target: e(0),
            delay: Delay::Inertial { reject: None },
            waveform: vec![],
        },
        StmtKind::Force {
            target: e(0),
            effective: true,
            value: e(1),
        },
        StmtKind::Release {
            target: e(0),
            effective: false,
        },
        StmtKind::VariableAssign {
            target: e(0),
            value: e(1),
        },
        StmtKind::Call(call),
        StmtKind::If {
            branches: vec![Branch {
                condition: e(0),
                body: vec![StmtId(0)],
            }],
            otherwise: vec![],
        },
        StmtKind::Case {
            matching: true,
            selector: e(0),
            alternatives: vec![Alternative {
                choices: vec![
                    Choice::Value(Value::Integer(1)),
                    Choice::Range(range()),
                    Choice::Others,
                ],
                body: vec![],
            }],
        },
        StmtKind::Loop {
            scheme: Scheme::Forever,
            body: vec![],
        },
        StmtKind::Loop {
            scheme: Scheme::While(e(0)),
            body: vec![],
        },
        StmtKind::Loop {
            scheme: Scheme::For {
                parameter: ObjectId(0),
                range: Bounds::Dynamic(attribute_range()),
            },
            body: vec![],
        },
        StmtKind::Next {
            outward: 0,
            condition: None,
        },
        StmtKind::Exit {
            outward: 1,
            condition: Some(e(0)),
        },
        StmtKind::Return { value: None },
        StmtKind::Unknown(UnknownId(0)),
    ];
    table!(
        stmts = kinds
            .iter()
            .map(|kind| Stmt {
                label: Some(name("l")),
                kind: kind.clone(),
                span: AT
            })
            .collect::<Vec<_>>(),
        r#"
        {"label":"l","kind":"null","span":[0,1,2]}
        {"label":"l","kind":{"wait":{"on":[0],"also":[1],"until":null,"timeout":1}},"span":[0,1,2]}
        {"label":"l","kind":{"assert":{"condition":0,"report":null,"severity":1}},"span":[0,1,2]}
        {"label":"l","kind":{"report":{"message":0,"severity":null}},"span":[0,1,2]}
        {"label":"l","kind":{"signal_assign":{"target":0,"delay":"transport","waveform":[{"value":1,"after":null}]}},"span":[0,1,2]}
        {"label":"l","kind":{"signal_assign":{"target":0,"delay":{"inertial":{"reject":null}},"waveform":[]}},"span":[0,1,2]}
        {"label":"l","kind":{"force":{"target":0,"effective":true,"value":1}},"span":[0,1,2]}
        {"label":"l","kind":{"release":{"target":0,"effective":false}},"span":[0,1,2]}
        {"label":"l","kind":{"variable_assign":{"target":0,"value":1}},"span":[0,1,2]}
        {"label":"l","kind":{"call":{"callee":{"subprogram":0},"object":0,"arguments":[1,null]}},"span":[0,1,2]}
        {"label":"l","kind":{"if":{"branches":[{"condition":0,"body":[0]}],"otherwise":[]}},"span":[0,1,2]}
        {"label":"l","kind":{"case":{"matching":true,"selector":0,"alternatives":[{"choices":[{"value":1},{"range":[3,"downto",0]},"others"],"body":[]}]}},"span":[0,1,2]}
        {"label":"l","kind":{"loop":{"scheme":"forever","body":[]}},"span":[0,1,2]}
        {"label":"l","kind":{"loop":{"scheme":{"while":0},"body":[]}},"span":[0,1,2]}
        {"label":"l","kind":{"loop":{"scheme":{"for":{"parameter":0,"range":{"dynamic":{"attribute":{"prefix":0,"dimension":0,"reverse":true}}}}},"body":[]}},"span":[0,1,2]}
        {"label":"l","kind":{"next":{"outward":0,"condition":null}},"span":[0,1,2]}
        {"label":"l","kind":{"exit":{"outward":1,"condition":0}},"span":[0,1,2]}
        {"label":"l","kind":{"return":{"value":null}},"span":[0,1,2]}
        {"label":"l","kind":{"unknown":0},"span":[0,1,2]}
        "#
    );
}

#[test]
fn expressions_have_a_json_form() {
    let operation = |operation| {
        ExprKind::Call(Call {
            callee: Callee::Operation(operation),
            object: None,
            arguments: vec![Some(e(0))],
        })
    };
    let kinds = vec![
        ExprKind::Value(Value::Integer(1)),
        ExprKind::Object(ObjectId(0)),
        ExprKind::Global(GlobalId(0)),
        ExprKind::Index {
            prefix: e(0),
            indexes: vec![e(1)],
        },
        ExprKind::Slice {
            prefix: e(0),
            range: Bounds::Static(range()),
        },
        ExprKind::Field {
            prefix: e(0),
            field: 1,
        },
        ExprKind::Dereference(e(0)),
        ExprKind::Attribute {
            prefix: e(0),
            attribute: name("event"),
            argument: None,
        },
        operation(Operation::Unary(UnaryOp::Condition)),
        operation(Operation::Binary(BinaryOp::MatchEq)),
        operation(Operation::Predefined(name("minimum"))),
        operation(Operation::Attribute {
            of: TypeId(2),
            attribute: name("pos"),
        }),
        operation(Operation::Package {
            declaration: DeclarationId(0),
            parameters: vec![DeclarationId(1)],
            result: Some(DeclarationId(2)),
        }),
        ExprKind::Aggregate(vec![Association {
            choices: vec![
                Choice::Field(0),
                Choice::Expr(e(0)),
                Choice::Dynamic(bounds()),
            ],
            value: e(1),
        }]),
        ExprKind::Convert(e(0)),
        ExprKind::Qualify(e(0)),
        ExprKind::Allocate(None),
        ExprKind::Unknown(UnknownId(0)),
    ];
    table!(
        exprs = kinds
            .iter()
            .map(|kind| Expr {
                ty: known(TypeId(0)),
                kind: kind.clone(),
                span: AT
            })
            .collect::<Vec<_>>(),
        r#"
        {"type":0,"kind":{"value":1},"span":[0,1,2]}
        {"type":0,"kind":{"object":0},"span":[0,1,2]}
        {"type":0,"kind":{"global":0},"span":[0,1,2]}
        {"type":0,"kind":{"index":{"prefix":0,"indexes":[1]}},"span":[0,1,2]}
        {"type":0,"kind":{"slice":{"prefix":0,"range":{"static":[3,"downto",0]}}},"span":[0,1,2]}
        {"type":0,"kind":{"field":{"prefix":0,"field":1}},"span":[0,1,2]}
        {"type":0,"kind":{"dereference":0},"span":[0,1,2]}
        {"type":0,"kind":{"attribute":{"prefix":0,"attribute":"event","argument":null}},"span":[0,1,2]}
        {"type":0,"kind":{"call":{"callee":{"operation":{"unary":"condition"}},"object":null,"arguments":[0]}},"span":[0,1,2]}
        {"type":0,"kind":{"call":{"callee":{"operation":{"binary":"match_eq"}},"object":null,"arguments":[0]}},"span":[0,1,2]}
        {"type":0,"kind":{"call":{"callee":{"operation":{"predefined":"minimum"}},"object":null,"arguments":[0]}},"span":[0,1,2]}
        {"type":0,"kind":{"call":{"callee":{"operation":{"attribute":{"of":2,"attribute":"pos"}}},"object":null,"arguments":[0]}},"span":[0,1,2]}
        {"type":0,"kind":{"call":{"callee":{"operation":{"package":{"declaration":0,"parameters":[1],"result":2}}},"object":null,"arguments":[0]}},"span":[0,1,2]}
        {"type":0,"kind":{"aggregate":[{"choices":[{"field":0},{"expr":0},{"dynamic":{"bounds":{"left":0,"direction":"to","right":1}}}],"value":1}]},"span":[0,1,2]}
        {"type":0,"kind":{"convert":0},"span":[0,1,2]}
        {"type":0,"kind":{"qualify":0},"span":[0,1,2]}
        {"type":0,"kind":{"allocate":null},"span":[0,1,2]}
        {"type":0,"kind":{"unknown":0},"span":[0,1,2]}
        "#
    );
}
