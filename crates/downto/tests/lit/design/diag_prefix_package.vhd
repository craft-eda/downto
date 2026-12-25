-- The cause of an unknown is an error in what a name denotes, not one in
-- another declaration of the package that is the prefix of the name, in an
-- expression or in a type mark (DS-12, LRM 8.3).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK:   unknown 0: the subtype of port a: error, DT0402 at t.vhd:{{[0-9.]+}}: division by zero
-- CHECK-NEXT:   unknown 1: the subtype of port b: error, DT0402 at t.vhd:{{[0-9.]+}}: division by zero
-- CHECK: error[DT0302]
-- CHECK-NOT: DT0600
-- FILE: t.vhd
package p is
  package inner is
    constant junk : bit := 7;
    constant z : natural := 1 / 0;
    subtype t is bit_vector;
  end package;
  constant k : natural := inner.z;
end package;
entity top is
  port (
    a : in bit_vector(work.p.k downto 0);
    b : in work.p.inner.t(work.p.k downto 0));
end entity;
architecture rtl of top is
begin
end architecture;
