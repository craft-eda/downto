-- A labelled concurrent statement that is a bare name instantiates a
-- component or calls a procedure (LRM 11.4, 11.7.1): a signal or an entity
-- named there is the wrong kind, and an entity name is not directly visible.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:229..230: error[DT0218]: s denotes signal s, not a component or a procedure
-- CHECK-NEXT: e.vhd:239..243: error[DT0206]: leaf is not declared
-- CHECK-NEXT: e.vhd:277..281: error[DT0218]: leaf denotes entity work.leaf, not a component or a procedure
-- CHECK-NOT: error
-- FILE: e.vhd
entity leaf is
end entity;
architecture rtl of leaf is
begin
end architecture;
entity lo is
end entity;
architecture a of lo is
  signal s : bit;
  component c is end component;
  procedure p is begin end procedure;
begin
  u1 : s;
  u2 : leaf;
  u3 : c;
  u4 : p;
  u5 : work.leaf;
end architecture;
