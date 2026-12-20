-- The subtype indication of an external name is resolved where it is
-- written (LRM 8.7), so an undeclared type mark is reported even though the
-- path is deferred.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.tb entity e.vhd
-- CHECK-NEXT: work.tb(a) architecture e.vhd
-- CHECK-NEXT: 43..45 tb -> work.tb@entity
-- CHECK-NEXT: 74..76 tb -> deferred(external)
-- CHECK-NEXT: 77..80 dut -> deferred(external)
-- CHECK-NEXT: 81..82 s -> deferred(external)
-- CHECK-NEXT: 85..91 nosuch -> unresolved
-- CHECK-NEXT: e.vhd:85..91: error[DT0206]: nosuch is not declared
-- CHECK-NOT: error
-- FILE: e.vhd
entity tb is
end entity;
architecture a of tb is
  alias es is << signal .tb.dut.s : nosuch >>;
begin
end architecture;
