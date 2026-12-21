-- A simple name as a choice of an array aggregate, which typing resolves,
-- is as static as what it denotes: a locally static constant, or a locally
-- static subtype as a discrete range (LRM 9.4.2 l).
-- RUN: downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK: constant c : local subtype local
-- CHECK-NEXT: 143..145 ua : local
-- CHECK-NEXT: 150..172 (m0 => 1, others => 0) : local
-- CHECK-NEXT: 151..153 m0 : local
-- CHECK-NEXT: 157..158 1 : local
-- CHECK-NEXT: 170..171 0 : local
-- CHECK-NEXT: constant d : local subtype local
-- CHECK-NEXT: 194..196 ua : local
-- CHECK-NEXT: 201..210 (ua => 2) : local
-- CHECK-NEXT: 202..204 ua : local
-- CHECK-NEXT: 208..209 2 : local
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype ua is natural range 0 to 3;
  type cs_t is array (ua range <>) of integer;
  constant m0 : ua := 0;
  constant c : cs_t(ua) := (m0 => 1, others => 0);
  constant d : cs_t(ua) := (ua => 2);
end;
