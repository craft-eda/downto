-- The component of one instance is not that of another (LRM 4.9), nor is
-- one seen through nested instances or an interface package: a
-- specification for the instance of the first does not name an instance of
-- an alias of the second (LRM 6.5.5, 6.6.1, 7.3.1).
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:762..764: error[DT0218]: u1 is an instance of component bar, not of component bar
-- CHECK-NEXT: t.vhd:810..812: error[DT0218]: u2 is an instance of component bar, not of component bar
-- CHECK-NOT: error
-- FILE: t.vhd
entity bar is end entity;
architecture x of bar is begin end architecture;
entity oth is end entity;
architecture x of oth is begin end architecture;
package gp is
  generic (k : integer);
  component bar is end component;
end package;
package gq is
  generic (k : integer);
  package j is new work.gp generic map (k => k);
  alias n is j.bar;
end package;
package q is new work.gq generic map (k => 1);
package r is new work.gq generic map (k => 1);
package i1 is new work.gp generic map (k => 1);
package i2 is new work.gp generic map (k => 1);
package gi is
  generic (package ip is new work.gp generic map (<>));
  alias n is ip.bar;
end package;
package s is new work.gi generic map (ip => work.i1);
entity top is end entity;
architecture a of top is
  for u1 : work.q.j.bar use entity work.oth(x);
  for u2 : work.i2.bar use entity work.oth(x);
begin
  u1 : work.r.n;
  u2 : work.s.n;
end architecture;
