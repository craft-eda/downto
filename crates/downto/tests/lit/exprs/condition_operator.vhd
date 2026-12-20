-- A condition of type STD_ULOGIC is converted by the visible "??"
-- (LRM 9.2.9); a BOOLEAN condition is not.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 157..158 s : ieee.std_logic_1164.std_ulogic
-- CHECK-NEXT: 160..161 b : std.standard.boolean
-- CHECK-NEXT: 181..182 ?? s : condition via ieee.std_logic_1164."??"
-- CHECK-NEXT: 181..182 s : ieee.std_logic_1164.std_ulogic
-- CHECK-NEXT: 194..195 o : std.standard.bit
-- CHECK-NEXT: 199..202 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 214..227 b and s = '0' : std.standard.boolean via implicit "and" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- CHECK-NEXT: 214..215 b : std.standard.boolean
-- CHECK-NEXT: 220..227 s = '0' : std.standard.boolean via implicit "=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- CHECK-NEXT: 220..221 s : ieee.std_logic_1164.std_ulogic
-- CHECK-NEXT: 224..227 '0' : ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'0'
-- CHECK-NEXT: 239..240 o : std.standard.bit
-- CHECK-NEXT: 244..247 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity e is
  port (s : in std_ulogic; b : in boolean; o : out bit);
end;
architecture a of e is
begin
  process (s, b) is
  begin
    if s then
      o <= '1';
    elsif b and s = '0' then
      o <= '0';
    end if;
  end process;
end;
