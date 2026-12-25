-- An instance has declarations of its own only of what its uninstantiated
-- package declares (LRM 4.9). A component declared around the package, or in
-- another one, is one component, whichever instance an alias of it is seen
-- through (LRM 6.6.1), so a configuration specification for it names those
-- instances (LRM 7.3.1).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT: u1: work.oth(x) [component bar]
-- CHECK-NEXT: u2: work.oth(x) [component bar]
-- CHECK-NEXT: u3: work.bar(x) [component bar]
-- CHECK-NEXT: u4: work.oth(x) [component bar]
-- CHECK-NOT: error
-- FILE: t.vhd
entity bar is end entity;
architecture x of bar is begin end architecture;
entity oth is end entity;
architecture x of oth is begin end architecture;
package cp is
  component bar is end component;
end package;
package lg is
  generic (k : integer);
  alias n is work.cp.bar;
end package;
package li is new work.lg generic map (k => 1);
entity top is end entity;
architecture a of top is
  component bar is end component;
  package g is
    generic (k : integer);
    alias n is bar;
    package inner is
      component bar is end component;
    end package;
    alias m is inner.bar;
  end package;
  package i1 is new g generic map (k => 1);
  package i2 is new g generic map (k => 2);
  for all : i1.n use entity work.oth(x);
  for all : work.cp.bar use entity work.oth(x);
begin
  u1 : i1.n;
  u2 : i2.n;
  u3 : i1.m;
  u4 : work.li.n;
end architecture;
