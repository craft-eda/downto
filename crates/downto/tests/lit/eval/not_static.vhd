-- Constants whose initial values read a generic, a signal, a function call
-- or an aggregate are not locally static (LRM 9.4.2); evaluation defers
-- them with the reason and reports no diagnostic.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   constant work.e(a).from_generic : deferred (generic)
-- CHECK-NEXT:   constant work.e(a).from_signal : deferred (object)
-- CHECK-NEXT:   constant work.e(a).from_call : deferred (call)
-- CHECK-NEXT:   constant work.e(a).from_aggregate : deferred (aggregate)
-- CHECK-NEXT:   constant work.e(a).fine = 4
-- CHECK-NEXT:   constant work.e(a).uses_fine = 8
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  generic (width : natural := 8);
end entity;
architecture a of e is
  signal s : natural := 3;
  function f (x : integer) return integer is
  begin
    return x;
  end function;
  constant from_generic : natural := width - 1;
  constant from_signal : natural := s;
  constant from_call : integer := f(1);
  constant from_aggregate : bit_vector(1 downto 0) := (others => '0');
  constant fine : natural := 4;
  constant uses_fine : natural := fine * 2;
begin
end architecture;
