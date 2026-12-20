-- An index subtype definition names a type mark before range <>, an index
-- constraint may be a discrete subtype or the 'range of a constrained array
-- type, and a loop range may be the 'range of an array object (LRM 5.3.2,
-- 16.2.3). In VHDL-2008 'range is not defined for a scalar subtype.
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 69..76 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 90..93 bit -> std.standard.bit@type
-- CHECK-NEXT: 112..119 integer -> std.standard.integer@type
-- CHECK-NEXT: 166..169 bit -> std.standard.bit@type
-- CHECK-NEXT: 184..188 word -> work.e(a).word@type
-- CHECK-NEXT: 189..192 idx -> work.e(a).idx@subtype
-- CHECK-NEXT: 208..212 word -> work.e(a).word@type
-- CHECK-NEXT: 213..216 buf -> work.e(a).buf@type
-- CHECK-NEXT: 217..222 range -> predefined-attribute
-- CHECK-NEXT: 265..266 w -> work.e(a).w@signal
-- CHECK-NEXT: 267..272 range -> predefined-attribute
-- CHECK-NEXT: 284..285 w -> work.e(a).w@signal
-- CHECK-NEXT: 286..287 i -> work.e(a).process#1.loop.i@loop-parameter
-- CHECK-NEXT: 292..295 '0' -> overloaded(2)
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  type word is array (natural range <>) of bit;
  subtype idx is integer range 0 to 3;
  type buf is array (0 to 3) of bit;
  signal v : word(idx);
  signal w : word(buf'range);
begin
  process is
  begin
    for i in w'range loop
      w(i) <= '0';
    end loop;
    wait;
  end process;
end architecture;
