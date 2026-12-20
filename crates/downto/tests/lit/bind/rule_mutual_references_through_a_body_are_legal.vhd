-- A package body may name a package that names the body's own package: the
-- body is a secondary unit, which no unit depends on (LRM 13.5).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.a package body e.vhd
-- CHECK-NEXT: 189..196 integer -> std.standard.integer@type
-- CHECK-NEXT: 219..223 work -> work@library
-- CHECK-NEXT: 224..225 b -> work.b@package
-- CHECK-NEXT: 226..228 kb -> work.b.kb@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package a is
  constant ka : integer := 1;
  function fa return integer;
end package;
package b is
  constant kb : integer := work.a.ka;
end package;
package body a is
  function fa return integer is
  begin
    return work.b.kb;
  end function;
end package body;
