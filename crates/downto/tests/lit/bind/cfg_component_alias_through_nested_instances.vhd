-- A configuration specification for the component of a package instance
-- names an instance of an alias of it, seen through the instance of the
-- package that declares both (LRM 4.9, 6.6.1, 7.3.1): with a label the
-- instance is of the component named, and all covers it.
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
package gq is
  generic (k : integer);
  package j is new work.gp generic map (k => k);
  alias n is j.bar;
end package;
package q is new work.gq generic map (k => 1);
entity top is end entity;
architecture a of top is
  for u2 : work.q.j.bar use entity work.oth(x);
  for u3 : work.q.n use entity work.oth(x);
begin
  u2 : work.q.n;
  u3 : work.q.j.bar;
end architecture;
architecture b of top is
  for all : work.q.j.bar use entity work.oth(x);
begin
  u1 : work.q.j.bar;
  u2 : work.q.n;
end architecture;
