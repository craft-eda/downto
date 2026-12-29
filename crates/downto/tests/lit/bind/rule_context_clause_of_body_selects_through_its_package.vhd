-- The context clause of a package body selects from a package nested in the
-- package, by its own name, by an alias and with `all`, as the context
-- clause of any other unit does (LRM 12.3 f, 12.4, 13.5 b).
-- RUN: downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package body e.vhd
-- CHECK: inner -> work.p.inner@package
-- CHECK-NEXT: n -> work.p.inner.n@constant
-- CHECK: other -> work.p.other@alias
-- CHECK-NEXT: m -> work.p.inner.m@constant
-- CHECK: inner -> work.p.inner@package
-- CHECK: n -> work.p.inner.n@constant
-- CHECK: m -> work.p.inner.m@constant
-- CHECK: o -> work.p.inner.o@constant
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  package inner is
    constant n : integer := 1;
    constant m : integer := 2;
    constant o : integer := 3;
  end package;
  alias other is inner;
end package;
use work.p.inner.n, work.p.other.m;
use work.p.inner.all;
package body p is
  constant c : integer := n + m + o;
end package body;
