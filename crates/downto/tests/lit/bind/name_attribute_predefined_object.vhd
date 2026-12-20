-- Predefined attributes of arrays, signals and named entities (LRM 16.2.3
-- to 16.2.5), including the 2008 'subtype and 'element (LRM 16.2.6).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..70 bit_vector -> std.standard.bit_vector@type
-- CHECK-NEXT: 93..94 v -> work.e(a).v@signal
-- CHECK-NEXT: 95..102 subtype -> predefined-attribute
-- CHECK-NEXT: 117..118 v -> work.e(a).v@signal
-- CHECK-NEXT: 119..126 element -> predefined-attribute
-- CHECK-NEXT: 141..144 bit -> std.standard.bit@type
-- CHECK-NEXT: 161..168 integer -> std.standard.integer@type
-- CHECK-NEXT: 172..173 v -> work.e(a).v@signal
-- CHECK-NEXT: 174..178 high -> predefined-attribute
-- CHECK-NEXT: 195..201 string -> std.standard.string@type
-- CHECK-NEXT: 205..206 e -> work.e@entity
-- CHECK-NEXT: 207..216 path_name -> predefined-attribute
-- CHECK-NEXT: 226..227 s -> work.e(a).s@signal
-- CHECK-NEXT: 231..232 s -> work.e(a).s@signal
-- CHECK-NEXT: 233..240 delayed -> predefined-attribute
-- CHECK-NEXT: 243..245 ns -> std.standard.ns@unit
-- CHECK-NEXT: 259..260 s -> work.e(a).s@signal
-- CHECK-NEXT: 280..281 s -> work.e(a).s@signal
-- CHECK-NEXT: 282..287 event -> predefined-attribute
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal v : bit_vector(0 to 3);
  signal w : v'subtype;
  signal x : v'element;
  signal s : bit;
  constant h : integer := v'high;
  constant n : string := e'path_name;
begin
  s <= s'delayed(1 ns);
  process (s) is
  begin
    if s'event then
    end if;
  end process;
end architecture;
