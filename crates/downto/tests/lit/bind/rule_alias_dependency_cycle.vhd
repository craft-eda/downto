-- Each package names the other, through an alias and an expanded name, so
-- neither can be analysed first (LRM 13.5).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:32..33: error[DT0211]: circular dependency: work.a -> work.b -> work.a
-- CHECK-NOT: error
-- FILE: e.vhd
package a is
  alias pa is work.b;
  constant ka : integer := 1;
end package;
package b is
  constant kb : integer := work.a.ka;
end package;
