-- The prefix of 'EVENT is a signal (LRM 16.2.4); both reference tools
-- reject a variable.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 96..103 v'event : error
-- CHECK-NEXT: 115..116 v : std.standard.bit
-- CHECK-NEXT: 120..123 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: t.vhd:96..103: error[DT0330]: the prefix of 'event must denote a signal, not a variable
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
begin
  process is
    variable v : bit;
  begin
    if v'event then
      v := '0';
    end if;
    wait;
  end process;
end;
