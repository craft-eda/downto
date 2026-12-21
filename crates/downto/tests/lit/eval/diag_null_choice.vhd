-- A choice that is a null range is allowed only when the array aggregate
-- has a single element association with a single choice (LRM 9.3.3.3).
-- Beside `others` (`with_others`, `in_string`, `by_subtype`, `rows`),
-- beside another choice of its own association (`with_alternative`,
-- `alone_alternative`), or beside another association (`after_range`,
-- `with_named`), it is DT0417 and the aggregate gets no value. The ok_
-- constants are the legal single null choices and print null arrays.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.s package t.vhd
-- CHECK-NEXT:   subtype work.s.empty = range 1 to 0
-- CHECK-NEXT:   type work.s.m = array (<>, <>)
-- CHECK-NEXT:   constant work.s.with_others : error
-- CHECK-NEXT:   constant work.s.with_alternative : error
-- CHECK-NEXT:   constant work.s.after_range : error
-- CHECK-NEXT:   constant work.s.in_string : error
-- CHECK-NEXT:   constant work.s.with_named : error
-- CHECK-NEXT:   constant work.s.by_subtype : error
-- CHECK-NEXT:   constant work.s.rows : error
-- CHECK-NEXT:   constant work.s.alone_alternative : error
-- CHECK-NEXT:   constant work.s.ok_null = "" (1 to 0)
-- CHECK-NEXT:   constant work.s.ok_string = "" (3 to 2)
-- CHECK-NEXT:   constant work.s.ok_subtype = "" (1 to 0)
-- CHECK-NEXT:   constant work.s.ok_rows = "" (1 to 0) (0 to 1)
-- CHECK-NEXT: t.vhd:165..171: error[DT0417]: null range choice 1 to 0 is allowed only as the single choice of an aggregate with one element association
-- CHECK-NEXT: t.vhd:249..255: error[DT0417]: null range choice 1 to 0 is allowed only as the single choice of an aggregate with one element association
-- CHECK-NEXT: t.vhd:351..357: error[DT0417]: null range choice 2 to 1 is allowed only as the single choice of an aggregate with one element association
-- CHECK-NEXT: t.vhd:424..430: error[DT0417]: null range choice 3 to 2 is allowed only as the single choice of an aggregate with one element association
-- CHECK-NEXT: t.vhd:494..500: error[DT0417]: null range choice 1 to 0 is allowed only as the single choice of an aggregate with one element association
-- CHECK-NEXT: t.vhd:567..572: error[DT0417]: null range choice 1 to 0 is allowed only as the single choice of an aggregate with one element association
-- CHECK-NEXT: t.vhd:637..643: error[DT0417]: null range choice 1 to 0 is allowed only as the single choice of an aggregate with one element association
-- CHECK-NEXT: t.vhd:716..722: error[DT0417]: null range choice 1 to 0 is allowed only as the single choice of an aggregate with one element association
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package s is
  subtype empty is integer range 1 to 0;
  type m is array (natural range <>, natural range <>) of bit;
  constant with_others : bit_vector(0 to 3) := (1 to 0 => '1', others => '0');
  constant with_alternative : bit_vector(0 to 3) := (1 to 0 | 2 => '1', others => '0');
  constant after_range : bit_vector(0 to 3) := (3 downto 2 => '1', 2 to 1 => '1', others => '0');
  constant in_string : string(1 to 4) := (3 to 2 => 'x', others => '-');
  constant with_named : bit_vector := (1 to 0 => '1', 0 => '0');
  constant by_subtype : bit_vector(0 to 3) := (empty => '1', others => '0');
  constant rows : m(0 to 1, 0 to 1) := (1 to 0 => "00", others => "11");
  constant alone_alternative : bit_vector := (1 to 0 | 0 => '1');
  constant ok_null : bit_vector := (1 to 0 => '1');
  constant ok_string : string := (3 to 2 => 'x');
  constant ok_subtype : bit_vector := (empty => '1');
  constant ok_rows : m := (1 to 0 => "01");
end package;
