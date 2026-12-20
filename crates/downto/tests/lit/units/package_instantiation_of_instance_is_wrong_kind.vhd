-- An instance cannot be instantiated again.
-- RUN: not downto units inst.vhd 2>&1 | FileCheck %s
-- CHECK: error[DT0204]: work.a is a package instance, expected an uninstantiated package
-- FILE: inst.vhd
package gen is
  generic (n : natural);
end package;
package a is new work.gen generic map (n => 1);
package b is new work.a;
