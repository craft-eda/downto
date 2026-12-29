-- In the context clause of a package body the name of the package is not
-- being declared: its scope does not begin there (LRM 12.2, 12.3). A use
-- clause of the library unit makes it visible, and later use clauses select
-- from it and from what it declares (LRM 12.4).
-- RUN: downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package body e.vhd
-- CHECK-NEXT: work -> work@library
-- CHECK-NEXT: p -> work.p@package
-- CHECK-NEXT: p -> work.p@package
-- CHECK-NEXT: k -> work.p.k@constant
-- CHECK-NEXT: p -> work.p@package
-- CHECK-NEXT: inner -> work.p.inner@package
-- CHECK-NEXT: inner -> work.p.inner@package
-- CHECK-NEXT: n -> work.p.inner.n@constant
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  package inner is
    constant n : integer := 1;
  end package;
  constant k : integer := 2;
end package;
use work.p;
use p.k, p.inner;
use inner.n;
package body p is
  constant c : integer := k + n;
end package body;
