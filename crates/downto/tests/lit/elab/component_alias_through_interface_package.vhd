-- An interface package denotes the instance associated with it (LRM 6.5.5),
-- so an alias for one of its components denotes, seen through an instance
-- of the package that declares both, the component of the actual (LRM 4.9,
-- 6.6.1). A configuration specification that names the component of the
-- actual applies to an instance of the alias (LRM 7.3.1), whether the
-- generic map is positional or named, the actual is itself an interface
-- package or a package of an enclosing instance, or the header that
-- declares the interface package holds its generic map (LRM 4.7).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT: u1: work.oth(x) [component bar]
-- CHECK-NEXT: u2: work.oth(x) [component bar]
-- CHECK-NEXT: u3: work.oth(x) [component bar]
-- CHECK-NEXT: u4: work.oth(x) [component bar]
-- CHECK-NEXT: u5: work.bar(x) [component bar]
-- CHECK-NEXT: u6: work.oth(x) [component bar]
-- CHECK-NEXT: u7: work.oth(x) [component bar]
-- CHECK-NEXT: v1: work.oth(x) [component bar]
-- CHECK-NEXT: v2: work.oth(x) [component bar]
-- CHECK-NEXT: v3: work.oth(x) [component bar]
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
package i2 is new work.gp generic map (k => 1);
package gi is
  generic (k : integer; package ip is new work.gp generic map (<>));
  alias n is ip.bar;
end package;
package named is new work.gi generic map (k => 1, ip => work.i1);
package positional is new work.gi generic map (1, work.i1);
package other is new work.gi generic map (1, work.i2);
-- The actual of the inner instance is the interface package of the outer.
package go is
  generic (package op is new work.gp generic map (<>));
  package inner is new work.gi generic map (1, op);
  alias n is inner.n;
end package;
package outer is new work.go generic map (op => work.i1);
-- The actual is an instance that the enclosing generic package declares.
package gh is
  generic (k : integer);
  package held is new work.gp generic map (k => k);
  package inner is new work.gi generic map (1, held);
  alias n is inner.n;
  alias also_held is held;
end package;
package holder is new work.gh generic map (1);
package by_alias is new work.gi generic map (1, work.holder.also_held);
package mapped is
  generic (package ip is new work.gp generic map (<>));
  generic map (ip => work.i1);
  alias n is ip.bar;
end package;
entity top is end entity;
architecture a of top is
  package mapped_here is
    generic (package ip is new work.gp generic map (<>));
    generic map (ip => work.i1);
    alias n is ip.bar;
  end package;
  for all : work.i1.bar use entity work.oth(x);
  for v1 : work.holder.n use entity work.oth(x);
  for v2, v3 : work.holder.held.bar use entity work.oth(x);
begin
  u1 : work.i1.bar;
  u2 : work.named.n;
  u3 : work.positional.n;
  u4 : work.outer.n;
  u5 : work.other.n;
  u6 : work.mapped.n;
  u7 : mapped_here.n;
  v1 : work.holder.held.bar;
  v2 : work.holder.n;
  v3 : work.by_alias.n;
end architecture;
