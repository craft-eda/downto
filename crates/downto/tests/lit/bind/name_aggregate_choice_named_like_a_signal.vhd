-- A simple name as an aggregate choice is a record element or an index value
-- (LRM 9.3.3); only the aggregate's type tells which, so it is deferred to
-- typing even when a signal, a constant, the architecture or the entity of
-- that name is visible.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.c10(rtl) architecture e.vhd
-- CHECK-NEXT: 46..49 c10 -> work.c10@entity
-- CHECK-NEXT: 86..89 bit -> std.standard.bit@type
-- CHECK-NEXT: 102..109 integer -> std.standard.integer@type
-- CHECK-NEXT: 142..145 bit -> std.standard.bit@type
-- CHECK-NEXT: 165..172 integer -> std.standard.integer@type
-- CHECK-NEXT: 192..195 rec -> work.c10(rtl).rec@type
-- CHECK-NEXT: 200..205 valid -> deferred(choice)
-- CHECK-NEXT: 209..212 '1' -> overloaded(2)
-- CHECK-NEXT: 214..218 data -> deferred(choice)
-- CHECK-NEXT: 239..242 rec -> work.c10(rtl).rec@type
-- CHECK-NEXT: 247..250 rtl -> deferred(choice)
-- CHECK-NEXT: 254..257 '0' -> overloaded(2)
-- CHECK-NEXT: 259..262 c10 -> deferred(choice)
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity c10 is
end entity;
architecture rtl of c10 is
  type rec is record
    valid : bit;
    data : integer;
  end record;
  signal valid : bit;
  constant data : integer := 4;
  signal r : rec := (valid => '1', data => 0);
  signal q : rec := (rtl => '0', c10 => 1);
begin
end architecture;
