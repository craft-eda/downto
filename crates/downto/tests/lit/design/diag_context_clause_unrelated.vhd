-- An error in a context clause explains nothing where every name denotes
-- something: the default reads an object that is not elaborated yet, which
-- no earlier stage reports so far (DS-12, LRM 14.2).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: the value of generic n: unsupported, DT0600 at
-- CHECK-NEXT: unknown 1: the value of generic m: error, DT0202 at t.vhd:{{[0-9.]+}}: no design unit work.nothing
-- CHECK: error[DT0202]
-- FILE: t.vhd
entity sub is
end entity;
architecture rtl of sub is
  constant c : natural := 3;
begin
end architecture;
use work.nothing.all;
entity top is
  generic (
    n : natural := << constant .top.u.c : natural >>;
    m : natural := member);
end entity;
architecture rtl of top is
begin
  u : entity work.sub;
end architecture;
