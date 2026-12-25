-- An interface package denotes its actual (LRM 6.5.5), so an alias of its
-- component is, seen through an instance, the component of the actual (LRM
-- 4.9, 6.6.1): a configuration specification can name the instance of either
-- for the other (LRM 7.3.1), with a label and with all.
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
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
package i1 is new work.gp generic map (k => 1);
package gi is
  generic (package ip is new work.gp generic map (<>));
  alias n is ip.bar;
end package;
package q is new work.gi generic map (ip => work.i1);
entity top is end entity;
architecture a of top is
  for u2 : work.i1.bar use entity work.oth(x);
  for u3 : work.q.n use entity work.oth(x);
begin
  u2 : work.q.n;
  u3 : work.i1.bar;
end architecture;
architecture b of top is
  for all : work.i1.bar use entity work.oth(x);
begin
  u1 : work.i1.bar;
  u2 : work.q.n;
end architecture;
