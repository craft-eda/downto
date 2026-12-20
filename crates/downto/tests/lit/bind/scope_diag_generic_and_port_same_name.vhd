-- Generics and ports share the entity's declarative region (LRM 12.1), so
-- the same identifier in both is a duplicate.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 27..34 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 57..60 bit -> std.standard.bit@type
-- CHECK-NEXT: e.vhd:50..51: error[DT0208]: w is already declared in this declarative region
-- CHECK-NEXT: e.vhd:23..24: note: first declared here
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
  generic (w : natural := 1);
  port (w : in bit);
end entity;
