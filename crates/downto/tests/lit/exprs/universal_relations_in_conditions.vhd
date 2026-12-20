-- Relations of universal expressions as if, assert, while, conditional
-- assignment and generate conditions (LRM 9.3.6, 9.2.9). Both reference
-- tools accept every one.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 64..74 7 downto 0 : std.standard.integer range
-- CHECK-NEXT: 64..65 7 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 73..74 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 124..137 2 * 3 > 1 + 4 : std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 124..129 2 * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 124..125 2 : universal_integer
-- CHECK-NEXT: 128..129 3 : universal_integer
-- CHECK-NEXT: 132..137 1 + 4 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 132..133 1 : universal_integer
-- CHECK-NEXT: 136..137 4 : universal_integer
-- CHECK-NEXT: 168..188 s'length - 1 > 0 + 0 : std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 168..180 s'length - 1 : universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 168..176 s'length : universal_integer attribute length
-- CHECK-NEXT: 168..169 s : std.standard.bit_vector
-- CHECK-NEXT: 179..180 1 : universal_integer
-- CHECK-NEXT: 183..188 0 + 0 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 183..184 0 : universal_integer
-- CHECK-NEXT: 187..188 0 : universal_integer
-- CHECK-NEXT: 200..213 2 * 3 < 1 + 4 : std.standard.boolean via implicit "<" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 200..205 2 * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 200..201 2 : universal_integer
-- CHECK-NEXT: 204..205 3 : universal_integer
-- CHECK-NEXT: 208..213 1 + 4 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 208..209 1 : universal_integer
-- CHECK-NEXT: 212..213 4 : universal_integer
-- CHECK-NEXT: 262..263 y : std.standard.bit
-- CHECK-NEXT: 267..270 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 276..289 2 * 3 > 1 + 4 : std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 276..281 2 * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 276..277 2 : universal_integer
-- CHECK-NEXT: 280..281 3 : universal_integer
-- CHECK-NEXT: 284..289 1 + 4 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 284..285 1 : universal_integer
-- CHECK-NEXT: 288..289 4 : universal_integer
-- CHECK-NEXT: 295..298 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 309..322 2 * 3 > 1 + 4 : std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 309..314 2 * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 309..310 2 : universal_integer
-- CHECK-NEXT: 313..314 3 : universal_integer
-- CHECK-NEXT: 317..322 1 + 4 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 317..318 1 : universal_integer
-- CHECK-NEXT: 321..322 4 : universal_integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  signal s : bit_vector(7 downto 0);
  signal y : bit;
begin
  process begin
    if 2 * 3 > 1 + 4 then null; end if;
    assert s'length - 1 > 0 + 0;
    while 2 * 3 < 1 + 4 loop exit; end loop;
    wait;
  end process;
  y <= '1' when 2 * 3 > 1 + 4 else '0';
  g : if 2 * 3 > 1 + 4 generate end generate;
end;
