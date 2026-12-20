-- Use clauses are allowed in process and block declarative parts and make
-- names visible within those statements (LRM 12.4, 11.2, 11.3).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: 150..154 work -> work@library
-- CHECK-NEXT: 155..156 p -> work.p@package
-- CHECK-NEXT: 174..175 s -> work.e(a).s@signal
-- CHECK-NEXT: 179..180 c -> work.p.c@constant
-- CHECK-NEXT: 230..234 work -> work@library
-- CHECK-NEXT: 235..236 p -> work.p@package
-- CHECK-NEXT: 237..238 c -> work.p.c@constant
-- CHECK-NEXT: 255..258 bit -> std.standard.bit@type
-- CHECK-NEXT: 262..263 c -> work.p.c@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p is
  constant c : bit := '1';
end package;
entity e is
end entity;
architecture a of e is
  signal s : bit;
begin
  pr : process is
    use work.p.all;
  begin
    s <= c;
    wait;
  end process;
  b : block is
    use work.p.c;
    signal t : bit := c;
  begin
  end block;
end architecture;
