-- An alias of a subprogram carries a signature (LRM 6.6.3, 4.5.3). The
-- signature's type marks resolve here; picking the subprogram that matches
-- the signature is overload resolution, so the name stays a candidate set.
-- RUN: downto bind --candidates --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 146..147 e -> work.e@entity
-- CHECK-NEXT: 165..169 work -> work@library
-- CHECK-NEXT: 170..173 pkg -> work.pkg@package
-- CHECK-NEXT: 174..175 f -> overloaded(2)
-- CHECK-NEXT: work.pkg.f[1]@function
-- CHECK-NEXT: work.pkg.f[2]@function
-- CHECK-NEXT: 177..184 integer -> std.standard.integer@type
-- CHECK-NEXT: 192..199 integer -> std.standard.integer@type
-- CHECK-NEXT: 217..224 integer -> std.standard.integer@type
-- CHECK-NEXT: 228..230 fi -> work.e(a).fi@alias
-- FILE: e.vhd
package pkg is
  function f(x : integer) return integer;
  function f(x : bit) return bit;
end package;
entity e is
end entity;
architecture a of e is
  alias fi is work.pkg.f [integer return integer];
  constant k : integer := fi(1);
begin
end architecture;
