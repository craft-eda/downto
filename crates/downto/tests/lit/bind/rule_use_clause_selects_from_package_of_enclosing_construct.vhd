-- A use clause names a declaration of a package that a construct around the
-- clause declares: an expanded name selects the package from the entity,
-- architecture, statement or subprogram (LRM 8.3, 12.3), and the prefix of
-- the whole name denotes a package, as it must (LRM 12.4).
-- RUN: downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK: k -> work.e.inner.k@constant
-- CHECK: k -> work.e.inner.k@constant
-- CHECK: work.e(a) architecture e.vhd
-- CHECK: work -> work@library
-- CHECK-NEXT: e -> work.e@entity
-- CHECK-NEXT: inner -> work.e.inner@package
-- CHECK-NEXT: k -> work.e.inner.k@constant
-- CHECK: a -> work.e(a)@architecture
-- CHECK-NEXT: own -> work.e(a).own@package
-- CHECK-NEXT: m -> work.e(a).own.m@constant
-- CHECK: k -> work.e.inner.k@constant
-- CHECK-NEXT: m -> work.e(a).own.m@constant
-- CHECK: f -> work.e(a).f@function
-- CHECK-NEXT: local -> work.e(a).f.local@package
-- CHECK: v -> work.e(a).f.local.v@constant
-- CHECK: b -> work.e(a).b@label
-- CHECK-NEXT: local -> work.e(a).b.local@package
-- CHECK: v -> work.e(a).b.local.v@constant
-- CHECK: e -> work.e@entity
-- CHECK-NEXT: pr -> work.e(a).pr@label
-- CHECK-NEXT: local -> work.e(a).pr.local@package
-- CHECK: v -> work.e(a).pr.local.v@constant
-- CHECK-NOT: unresolved
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
  package inner is
    constant k : integer := 1;
  end package;
  use e.inner.k;
  constant c : integer := k;
end entity;
architecture a of e is
  package own is
    constant m : integer := 2;
  end package;
  use work.e.inner.k;
  use a.own.m;
  constant d : integer := k + m;
  function f return integer is
    package local is
      constant v : integer := 3;
    end package;
    use f.local.all;
  begin
    return v;
  end function;
begin
  b : block is
    package local is
      constant v : integer := 4;
    end package;
    use b.local.v;
    constant n : integer := v;
  begin
  end block;
  pr : process is
    package local is
      constant v : integer := 5;
    end package;
    use e.pr.local.v;
    variable n : integer := v;
  begin
    wait;
  end process;
end architecture;
