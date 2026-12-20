-- Only an earlier use clause can make a prefix visible: before any clause
-- selects from a library unit the prefix is DT0200; after one that selects
-- any member, even another one, it is left to name resolution.
-- RUN: not downto units outer.vhd a.vhd b.vhd 2>&1 | FileCheck %s
-- CHECK: work.a entity a.vhd:{{[0-9.]+}}
-- CHECK-NEXT: deps work.outer
-- CHECK-NEXT: work.b entity b.vhd:{{[0-9.]+}}
-- CHECK-NEXT: deps work.outer
-- CHECK: a.vhd:4..9: error[DT0200]: inner is not visible in a context clause
-- CHECK-NOT: {{[a-z]}}
-- FILE: outer.vhd
package outer is
  package inner is
    constant k : integer := 3;
  end package;
end package;
-- FILE: a.vhd
use inner.all;
use work.outer.inner;
entity a is end;
-- FILE: b.vhd
use work.outer.k;
use inner.all;
entity b is end;
