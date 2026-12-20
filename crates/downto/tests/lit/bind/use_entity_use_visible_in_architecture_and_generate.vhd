-- A use clause in an entity declarative part extends into its architectures
-- (LRM 12.1, 12.4); a generate body may hold its own use clause (LRM 11.8).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 71..75 work -> work@library
-- CHECK-NEXT: 76..77 p -> work.p@package
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK: 138..139 c -> work.p.c@constant
-- CHECK: 185..186 c -> work.p.c@constant
-- CHECK: 210..211 c -> work.p.c@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p is
  constant c : bit := '1';
end package;
entity e is
  use work.p.all;
end entity;
architecture a of e is
  signal s : bit := c;
begin
  g : if true generate
    use work.p.c;
    signal t : bit := c;
  begin
  end generate;
end architecture;
