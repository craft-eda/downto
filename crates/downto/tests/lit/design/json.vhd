-- The JSON is one line in a canonical form that begins with the format and
-- its version: no white space, every member present in a fixed order, a
-- table of a pending part null (DS-1, DS-3, DS-12, DS-13).
-- RUN: downto design --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: {"format":"downto-design","version":1,"files":[{"path":"<std>/standard.vhd","library":"std"},{"path":"t.vhd","library":"work"}],"configuration":null,"top":0,"units":[{"library":"work","entity":"top","architecture":"rtl","entity_span":[1,7,10],"architecture_span":[1,123,126],"declarations":[{"library":"std","path":[{"name":{"name":"standard","signature":null,"homograph":0}},{"name":{"name":"integer","signature":null,"homograph":0}}],"uninstantiated":null,"span":[0,{{[0-9]+}},{{[0-9]+}}]},
-- CHECK-SAME: "types":[{"base":{"declared":0},"mark":1,"kind":{"integer":{"range":{"static":[0,"to",2147483647]}}}},{"base":{"declared":2},"mark":2,"kind":{"enumeration":{"literals":["'0'","'1'"],"range":{"static":[0,"to",1]}}}},{"base":{"declared":3},"mark":null,"kind":{"array":{"indexes":[{"type":0,"range":{"static":[3,"downto",0]}}],"element":1}}}]
-- CHECK-SAME: "unknowns":[],"generics":[{"name":"n","kind":{"constant":0},"span":[1,30,31]}],"ports":[{"object":1,"mode":"in"}],"objects":[{"name":"n","kind":"constant","type":0,"init":{"value":4},"region":0,"span":[1,30,31]},{"name":"d","kind":{"port":{"resolution":"unresolved"}},"type":2,"init":null,"region":0,"span":[1,62,63]}],"globals":null,"regions":[{"parent":null,"label":null,"kind":"design_entity","span":[1,123,126]}],"instances":null,"children":null,"processes":null,"subprograms":null,"exprs":null,"stmts":null,"attributes":null,"pending":["port_defaults","declared_objects","regions","instances","processes","subprograms","attributes"]}]}
-- FILE: t.vhd
entity top is
  generic (
    n : natural := 4);
  port (
    d : in bit_vector(n - 1 downto 0));
end entity;
architecture rtl of top is
begin
end architecture;
