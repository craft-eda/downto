-- The attributes that apply to any object or signal apply to those of a
-- generic type: 'SUBTYPE as a type mark, 'SIMPLE_NAME, and the signal
-- attributes, typed with the generic type or with their own result type
-- (LRM 6.5.3, 16.2.2, 16.2.4, 16.2.5). NVC 1.23.1 and GHDL 6.1.0 accept
-- it.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.g package t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
package g is
  generic (type t);
  function f(x : t) return integer;
end package;
package body g is
  function f(x : t) return integer is
    variable y : x'subtype := x;
    constant name : string := x'simple_name;
  begin
    if y = x then
      return name'length;
    end if;
    return 0;
  end function;
end package body;
entity ge is
  generic (type u);
end entity;
architecture a of ge is
  signal s : u;
  signal d : boolean;
begin
  process (s)
    variable v : u;
    variable b : boolean;
    variable tm : time;
  begin
    v := s'last_value;
    b := s'event or s'active or s'stable(1 ns);
    tm := s'last_event;
    d <= s'quiet;
  end process;
end architecture;
package gi is new work.g generic map (t => bit_vector(0 to 3));
