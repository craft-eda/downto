-- The architecture extends the entity's region (LRM 12.1), so a signal named
-- like a port is a duplicate declaration (LRM 12.3).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 27..30 bit -> std.standard.bit@type
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 63..64 e -> work.e@entity
-- CHECK-NEXT: 81..84 bit -> std.standard.bit@type
-- CHECK-NEXT: e.vhd:77..78: error[DT0208]: p is already declared in this declarative region
-- CHECK-NEXT: e.vhd:20..21: note: first declared here
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
  port (p : in bit);
end entity;
architecture a of e is
  signal p : bit;
begin
end architecture;
