-- A nonobject alias may denote a package (LRM 6.6.3); the alias then
-- prefixes expanded names like the package itself (LRM 8.3).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 99..100 e -> work.e@entity
-- CHECK-NEXT: 117..121 work -> work@library
-- CHECK-NEXT: 122..125 pkg -> work.pkg@package
-- CHECK-NEXT: 142..149 integer -> std.standard.integer@type
-- CHECK-NEXT: 153..154 q -> work.e(a).q@alias
-- CHECK-NEXT: 155..156 c -> work.pkg.c@constant
-- FILE: e.vhd
package pkg is
  constant c : integer := 1;
end package;
entity e is
end entity;
architecture a of e is
  alias q is work.pkg;
  constant k : integer := q.c;
begin
end architecture;
