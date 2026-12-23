-- In its own context clause a package is not yet in its library (LRM 13.5):
-- `use p.k` there, with p made visible by `use work.all`, makes p depend on
-- itself, which is reported once. The simple name p does not yet denote
-- the package as declared, as it does after `is` (LRM 12.3). The values of
-- the instance p declares would need themselves and are not computed.
-- RUN: not downto eval e.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package e.vhd
-- CHECK-NEXT:   constant work.p.k = 0
-- CHECK-NEXT:   constant work.p.e : deferred (instance)
-- CHECK-NEXT: e.vhd:103..106: error[DT0211]: design unit work.p depends on itself
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
package g is
  generic (n : integer := 1);
  constant k : integer := n;
end package;
use work.all;
use p.k;
package p is
  constant k : integer := 0;
  package i is new work.g generic map (n => 5);
  constant e : integer := i.k;
end package;
