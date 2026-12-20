-- A simple name as an aggregate choice is a record element or an index value
-- (LRM 9.3.3); only the aggregate's type tells which, so it is deferred to
-- typing even when a signal, a constant, the architecture or the entity of
-- that name is visible.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.c10(rtl) architecture e.vhd
-- CHECK-NEXT: 46..49 c10 -> work.c10@entity
-- CHECK-NEXT: 86..89 bit -> std.standard.bit@type
-- CHECK-NEXT: 102..109 integer -> std.standard.integer@type
-- CHECK-NEXT: 158..161 bit -> std.standard.bit@type
-- CHECK-NEXT: 173..180 integer -> std.standard.integer@type
-- CHECK-NEXT: 213..216 bit -> std.standard.bit@type
-- CHECK-NEXT: 236..243 integer -> std.standard.integer@type
-- CHECK-NEXT: 263..266 rec -> work.c10(rtl).rec@type
-- CHECK-NEXT: 271..276 valid -> deferred(choice)
-- CHECK-NEXT: 280..283 '1' -> overloaded(2)
-- CHECK-NEXT: 285..289 data -> deferred(choice)
-- CHECK-NEXT: 310..315 named -> work.c10(rtl).named@type
-- CHECK-NEXT: 320..323 rtl -> deferred(choice)
-- CHECK-NEXT: 327..330 '0' -> overloaded(2)
-- CHECK-NEXT: 332..335 c10 -> deferred(choice)
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity c10 is
end entity;
architecture rtl of c10 is
  type rec is record
    valid : bit;
    data : integer;
  end record;
  type named is record
    rtl : bit;
    c10 : integer;
  end record;
  signal valid : bit;
  constant data : integer := 4;
  signal r : rec := (valid => '1', data => 0);
  signal q : named := (rtl => '0', c10 => 1);
begin
end architecture;
