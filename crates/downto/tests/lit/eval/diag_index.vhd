-- DT0406 marks an index or a slice bound outside the index range of the
-- prefix, and a slice, null or not, whose direction differs from the
-- prefix's (LRM 8.4, 8.5). A null slice may name any bounds. The ok_
-- constants are the clean twins. NVC 1.23.1 and GHDL 6.1.0 reject every
-- bad_ constant alone.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   constant work.p.s = "abc" (1 to 3)
-- CHECK-NEXT:   constant work.p.ok_index = 'c'
-- CHECK-NEXT:   constant work.p.bad_index : error
-- CHECK-NEXT:   constant work.p.ok_slice = "bc" (2 to 3)
-- CHECK-NEXT:   constant work.p.null_slice = "" (5 to 4)
-- CHECK-NEXT:   constant work.p.bad_slice : error
-- CHECK-NEXT:   constant work.p.bad_dir : error
-- CHECK-NEXT:   constant work.p.bad_null_dir : error
-- CHECK-NEXT: t.vhd:124..125: error[DT0406]: index 4 is outside the index range 1 to 3
-- CHECK-NEXT: t.vhd:251..257: error[DT0406]: slice 2 to 4 is outside the index range 1 to 3
-- CHECK-NEXT: t.vhd:293..303: error[DT0406]: slice 3 downto 2 is descending, but its prefix has the index range 1 to 3
-- CHECK-NEXT: t.vhd:344..354: error[DT0406]: slice 2 downto 3 is descending, but its prefix has the index range 1 to 3
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant s : string := "abc";
  constant ok_index : character := s(3);
  constant bad_index : character := s(4);
  constant ok_slice : string := s(2 to 3);
  constant null_slice : string := s(5 to 4);
  constant bad_slice : string := s(2 to 4);
  constant bad_dir : string := s(3 downto 2);
  constant bad_null_dir : string := s(2 downto 3);
end package;
