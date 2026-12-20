-- A named generic formal of a direct entity instantiation must be a generic
-- of that entity (LRM 6.5.7.1, 7.3.2.2).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 126..129 top -> work.top@entity
-- CHECK-NEXT: 152..156 work -> work@library
-- CHECK-NEXT: 157..161 leaf -> work.leaf@entity
-- CHECK-NEXT: 162..163 a -> work.leaf(a)@architecture
-- CHECK-NEXT: 178..183 width -> unresolved
-- CHECK-NOT: error
-- CHECK: e.vhd:178..183: error[DT0219]: width is not a formal of entity work.leaf
-- CHECK-NOT: error
-- FILE: e.vhd
entity leaf is
  generic (w : natural := 1);
end;
architecture a of leaf is
begin
end;
entity top is
end;
architecture rtl of top is
begin
  u : entity work.leaf(a) generic map (width => 2);
end;
