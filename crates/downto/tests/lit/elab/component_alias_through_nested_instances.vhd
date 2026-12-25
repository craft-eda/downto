-- An instance of a package is equivalent to a package with declarations of
-- its own (LRM 4.9), instances it declares and components of those
-- included. So an alias for a component of a package instance that a
-- generic package declares denotes, seen through an instance of the generic
-- package, the component that the selected name through both instances
-- denotes (LRM 6.6.1), and a configuration specification that names the
-- component either way applies to both instances (LRM 7.3.1): written with
-- all, with labels, and with the package itself named through an alias.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   a: work.all_of(a)
-- CHECK-NEXT:     u1: work.oth(x) [component bar]
-- CHECK-NEXT:     u2: work.oth(x) [component bar]
-- CHECK-NEXT:     u3: work.oth(x) [component bar]
-- CHECK-NEXT:     u4: work.oth(x) [component bar]
-- CHECK-NEXT:     u5: work.bar(x) [component bar]
-- CHECK-NEXT:   l: work.labels(a)
-- CHECK-NEXT:     u1: work.oth(x) [component bar]
-- CHECK-NEXT:     u2: work.oth(x) [component bar]
-- CHECK-NEXT:     u3: work.oth(x) [component bar]
-- CHECK-NEXT:     u4: work.oth(x) [component bar]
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
  alias jj is j;
  alias m is jj.bar;
end package;
package q is new work.gq generic map (k => 1);
package r is new work.gq generic map (k => 1);
entity all_of is end entity;
architecture a of all_of is
  for all : work.q.j.bar use entity work.oth(x);
begin
  u1 : work.q.j.bar;
  u2 : work.q.n;
  u3 : work.q.jj.bar;
  u4 : work.q.m;
  u5 : work.r.n;
end architecture;
entity labels is end entity;
architecture a of labels is
  for u1 : work.q.n use entity work.oth(x);
  for u2 : work.q.j.bar use entity work.oth(x);
  for u3 : work.q.m use entity work.oth(x);
  for u4 : work.q.jj.bar use entity work.oth(x);
begin
  u1 : work.q.j.bar;
  u2 : work.q.n;
  u3 : work.q.jj.bar;
  u4 : work.q.m;
end architecture;
entity top is end entity;
architecture a of top is
begin
  a : entity work.all_of;
  l : entity work.labels;
end architecture;
