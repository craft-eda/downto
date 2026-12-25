-- The signature of an overloaded declaration in JSON: its types are entries
-- of the table of declarations before it (DS-1, DS-3, LRM 4.5.3).
-- RUN: downto design --format=json --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: "path":[{"name":{"name":"p","signature":null,"homograph":0}},{"name":{"name":"inner","signature":null,"homograph":0}},{"name":{"name":"pick","signature":{"types":{"parameters":[{"declared":{{[0-9]+}}}],"result":{"declared":{{[0-9]+}}}}},"homograph":0}}],"uninstantiated":null,
-- CHECK-SAME: "path":[{"name":{"name":"p","signature":null,"homograph":0}},{"name":{"name":"i1","signature":null,"homograph":0}},{"name":{"name":"pick","signature":{"types":{"parameters":[{"declared":{{[0-9]+}}}],"result":{"declared":{{[0-9]+}}}}},"homograph":0}}],"uninstantiated":{{[0-9]+}},
-- FILE: t.vhd
package p is
  package inner is
    generic (type t);
    type vec is array (natural range <>) of t;
    function pick (v : vec) return t;
    subtype r is pick t;
  end package;
  package i1 is new inner generic map (t => bit);
end package;
entity top is
  port (
    d : in work.p.i1.r);
end entity;
architecture rtl of top is
begin
end architecture;
