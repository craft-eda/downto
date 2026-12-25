-- A deferred constant whose value is not known because it has no full
-- declaration is unknown because of that error, although the reads of it
-- have warnings, also through another deferred constant (DS-12, LRM 4.8).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: the subtype of port a: error, DT0220 at t.vhd:{{[0-9.]+}}: deferred constant x has no full declaration
-- CHECK-NEXT: unknown 1: the subtype of port b: error, DT0220 at t.vhd:{{[0-9.]+}}: deferred constant x has no full declaration
-- CHECK: warning[DT0470]
-- CHECK-NOT: DT0600
-- FILE: t.vhd
package e is
  constant x : natural;
end package;
package body e is
end package body;
package q is
  constant unrelated : bit := 7;
  constant d : natural;
end package;
package body q is
  constant d : natural := work.e.x;
end package body;
entity top is
  port (
    a : in bit_vector(work.e.x downto 0);
    b : in bit_vector(work.q.d downto 0));
end entity;
architecture rtl of top is
begin
end architecture;
