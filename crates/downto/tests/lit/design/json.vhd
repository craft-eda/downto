-- The JSON is one line in a canonical form that begins with the format and
-- its version: no white space, every member present in a fixed order, a
-- table of a pending part null (DS-1, DS-12, DS-13).
-- RUN: downto design --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: {"format":"downto-design","version":1,"files":[{"path":"t.vhd","library":"work"}],"configuration":null,"top":0,"units":[{"library":"work","entity":"top","architecture":"rtl","entity_span":[0,7,10],"architecture_span":[0,123,126],"types":[
-- CHECK-SAME: {"base":"std.standard.integer","mark":"natural","kind":"integer","range":[0,"to",2147483647]}
-- CHECK-SAME: "literals":["'0'","'1'"],"range":[0,"to",1]}
-- CHECK-SAME: {"base":"std.standard.bit_vector","mark":null,"kind":"array","indexes":[{"type":0,"range":[3,"downto",0]}],"element":1}
-- CHECK-SAME: "unknowns":[],"generics":[{"name":"n","kind":"constant","type":0,"value":4,"span":[0,29,30]}],"ports":[{"object":0,"mode":"in","default":null}],"objects":[{"name":"d","kind":"port","resolution":null,"type":2,"value":null,"region":0,"span":[0,59,60]}],"globals":null,"regions":[{"parent":null,"label":null,"kind":"design_entity","span":[0,123,126]}],"instances":null,"processes":null,"subprograms":null,"exprs":null,"stmts":null,"attributes":null,"pending":[{"part":"port defaults","requirement":"DS-4"},{"part":"declared objects","requirement":"DS-5"},{"part":"nested blocks","requirement":"DS-6"},{"part":"instances","requirement":"DS-7"},{"part":"processes","requirement":"DS-8"},{"part":"subprograms","requirement":"DS-10"},{"part":"attributes","requirement":"DS-5"}]}]}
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
