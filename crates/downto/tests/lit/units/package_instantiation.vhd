-- A package instantiation depends on its uninstantiated package, named with or without a library.
-- RUN: downto units util=gen.vhd inst.vhd | FileCheck %s
-- CHECK: work.p8 package instance of util.gen inst.vhd:14..62
-- CHECK-NEXT: deps util.gen
-- CHECK-NEXT: work.p9 package instance of util.gen
-- CHECK-NEXT: deps util.gen
-- FILE: gen.vhd
package gen is
  generic (n : natural);
end package;
-- FILE: inst.vhd
library util;
package p8 is new util.gen generic map (n => 8);
library util;
use util.gen;
package p9 is new gen generic map (n => 9);
