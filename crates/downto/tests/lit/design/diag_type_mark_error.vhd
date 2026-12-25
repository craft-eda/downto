-- A subtype whose type mark has an error cites that error, though its
-- constraint reads a deferred constant without a value too (DS-12).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: unknown 0: the subtype of port x: error, DT0206 at t.vhd:{{[0-9.]+}}: nothing is not declared
-- CHECK-NEXT: port x : in unknown 0, resolution unknown 0 at
-- FILE: t.vhd
package p is
  constant d : natural;
  type b is array (natural range <>) of nothing;
end package;
entity top is
  port (
    x : in work.p.b(work.p.d downto 0));
end entity;
architecture rtl of top is
begin
end architecture;
