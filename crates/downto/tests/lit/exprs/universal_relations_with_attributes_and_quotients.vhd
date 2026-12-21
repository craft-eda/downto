-- Attribute values and physical quotients are universal operands like
-- literals in relations (LRM 9.3.6). Both reference tools accept them.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 64..74 7 downto 0 : std.standard.integer range
-- CHECK-NEXT: 64..65 7 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 73..74 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 103..130 s'length * 2 = s'length + 8 : std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 103..115 s'length * 2 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 103..111 s'length : universal_integer attribute length
-- CHECK-NEXT: 103..104 s : std.standard.bit_vector
-- CHECK-NEXT: 114..115 2 : universal_integer
-- CHECK-NEXT: 118..130 s'length + 8 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 118..126 s'length : universal_integer attribute length
-- CHECK-NEXT: 118..119 s : std.standard.bit_vector
-- CHECK-NEXT: 129..130 8 : universal_integer
-- CHECK-NEXT: 158..187 s'high - s'low + 1 = s'length : std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 158..176 s'high - s'low + 1 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 158..172 s'high - s'low : std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 158..164 s'high : std.standard.integer attribute high
-- CHECK-NEXT: 158..159 s : std.standard.bit_vector
-- CHECK-NEXT: 167..172 s'low : std.standard.integer attribute low
-- CHECK-NEXT: 167..168 s : std.standard.bit_vector
-- CHECK-NEXT: 175..176 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 179..187 s'length : std.standard.integer (from universal_integer) attribute length
-- CHECK-NEXT: 179..180 s : std.standard.bit_vector
-- CHECK-NEXT: 215..235 10 ns / 1 ps > 2 * 3 : std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 215..227 10 ns / 1 ps : universal_integer via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- CHECK-NEXT: 215..220 10 ns : std.standard.time
-- CHECK-NEXT: 223..227 1 ps : std.standard.time
-- CHECK-NEXT: 230..235 2 * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 230..231 2 : universal_integer
-- CHECK-NEXT: 234..235 3 : universal_integer
-- CHECK-NEXT: 263..281 1 ns / 1 ps = 1000 : std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 263..274 1 ns / 1 ps : universal_integer via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- CHECK-NEXT: 263..267 1 ns : std.standard.time
-- CHECK-NEXT: 270..274 1 ps : std.standard.time
-- CHECK-NEXT: 277..281 1000 : universal_integer
-- CHECK-NEXT: 309..332 1 ns / 1 ps + 1 > 2 * 3 : std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 309..324 1 ns / 1 ps + 1 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 309..320 1 ns / 1 ps : universal_integer via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- CHECK-NEXT: 309..313 1 ns : std.standard.time
-- CHECK-NEXT: 316..320 1 ps : std.standard.time
-- CHECK-NEXT: 323..324 1 : universal_integer
-- CHECK-NEXT: 327..332 2 * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 327..328 2 : universal_integer
-- CHECK-NEXT: 331..332 3 : universal_integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  signal s : bit_vector(7 downto 0);
  constant a : boolean := s'length * 2 = s'length + 8;
  constant b : boolean := s'high - s'low + 1 = s'length;
  constant c : boolean := 10 ns / 1 ps > 2 * 3;
  constant d : boolean := 1 ns / 1 ps = 1000;
  constant f : boolean := 1 ns / 1 ps + 1 > 2 * 3;
begin
end;
