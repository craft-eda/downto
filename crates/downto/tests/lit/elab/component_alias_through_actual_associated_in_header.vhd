-- The actual of an interface package can itself be an interface package,
-- which the header that declares it associates (LRM 4.7, 6.5.5). A component
-- seen through both is that of the last actual (LRM 4.9, 6.6.1), so
-- configuration specifications for it apply (LRM 7.3.1), with all and with
-- a label, and those for another instance do not.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT: u1: work.oth(x) [component c]
-- CHECK-NEXT: u2: work.oth(x) [component c]
-- CHECK-NEXT: u3: work.oth(x) [component c]
-- CHECK-NEXT: w1: work.c(x) [component c]
-- CHECK-NEXT: w2: work.c(x) [component c]
-- CHECK-NEXT: v1: work.oth(x) [component c]
-- CHECK-NOT: error
-- FILE: t.vhd
entity c is end entity;
architecture x of c is begin end architecture;
entity oth is end entity;
architecture x of oth is begin end architecture;
package gp is
  generic (k : integer);
  type t is (lo, hi);
  constant n : integer := k;
  component c is end component;
end package;
package i1 is new work.gp generic map (k => 1);
package i2 is new work.gp generic map (k => 2);
package m1 is
  generic (package ip is new work.gp generic map (<>));
  generic map (ip => work.i1);
  alias pa is ip;
end package;
package m2 is
  generic (package ip is new work.gp generic map (<>));
  generic map (ip => work.i2);
  alias pa is ip;
end package;
package gq is
  generic (package op is new work.gp generic map (<>));
  package n is
    generic (package iq is new work.gp generic map (<>));
    generic map (iq => op);
    alias pb is iq;
    alias b is iq.c;
  end package;
  alias po is op;
end package;
package q1 is new work.gq generic map (op => work.m1.pa);
package q2 is new work.gq generic map (op => work.m2.pa);
entity top is end entity;
architecture a of top is
  for all : work.i1.c use entity work.oth(x);
  for v1 : work.i2.c use entity work.oth(x);
begin
  u1 : work.q1.n.pb.c;
  u2 : work.q1.n.b;
  u3 : work.q1.po.c;
  w1 : work.q2.n.pb.c;
  w2 : work.q2.po.c;
  v1 : work.q2.n.b;
end architecture;
