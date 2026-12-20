-- An entity made directly visible by use work.all is not a component, so it
-- cannot be instantiated with the reserved word component (LRM 11.7.1).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 80..84 work -> work@library
-- CHECK-NEXT: 110..113 top -> work.top@entity
-- CHECK-NEXT: 139..143 leaf -> work.leaf@entity
-- CHECK-NOT: error
-- CHECK: e.vhd:139..143: error[DT0218]: leaf denotes entity work.leaf, not a component
-- CHECK-NOT: error
-- FILE: e.vhd
entity leaf is
end;
architecture a of leaf is
begin
end;
entity top is
end;
use work.all;
architecture rtl of top is
begin
  u : component leaf;
end;
