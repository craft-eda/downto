-- The path of an external name is looked up at elaboration (LRM 8.7), so
-- its elements are deferred; the subtype indication resolves at once.
-- RUN: downto bind --unit work.tb e.vhd | FileCheck %s
-- CHECK: work.tb entity e.vhd
-- CHECK-NEXT: work.tb(a) architecture e.vhd
-- CHECK-NEXT: 43..45 tb -> work.tb@entity
-- CHECK-NEXT: 74..76 tb -> deferred(external)
-- CHECK-NEXT: 77..80 dut -> deferred(external)
-- CHECK-NEXT: 81..82 s -> deferred(external)
-- CHECK-NEXT: 85..88 bit -> std.standard.bit@type
-- CHECK-NEXT: 108..118 bit_vector -> std.standard.bit_vector@type
-- CHECK-NEXT: 142..145 dut -> deferred(external)
-- CHECK-NEXT: 146..147 v -> deferred(external)
-- CHECK-NEXT: 150..160 bit_vector -> std.standard.bit_vector@type
-- CHECK-NEXT: 193..196 top -> deferred(external)
-- CHECK-NEXT: 197..198 v -> deferred(external)
-- CHECK-NEXT: 201..208 integer -> std.standard.integer@type
-- FILE: e.vhd
entity tb is
end entity;
architecture a of tb is
  alias es is << signal .tb.dut.s : bit >>;
  constant k : bit_vector(0 to 1) := << constant dut.v : bit_vector >>;
  alias ev is << variable ^.top.v : integer >>;
begin
end architecture;
