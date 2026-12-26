-- The object an access value designates has the designated subtype of the
-- access type (LRM 5.4.1, 8.1), also where the dereference is implicit in
-- an indexed name, a slice or a selected name. A case statement over it, or
-- over a part of it, gives each value of that subtype once (10.9), and an
-- index, a slice or a value assigned to it that is known not to fit is an
-- error of the execution (8.4, 8.5, 10.6.2). The bounds of an object whose
-- designated subtype is unconstrained are not known.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: t.vhd:441..445: error[DT0438]: value '1' of the subtype bit of this expression is given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:561..570: error[DT0438]: the choices give 1 of the 4 values of length 2 of this expression, without others (LRM 10.9)
-- CHECK-NEXT: t.vhd:669..674: error[DT0440]: this choice has 3 elements, so it is no value of the subtype of the expression, which has 4 (LRM 10.9)
-- CHECK-NEXT: t.vhd:820..825: error[DT0438]: values 0 to 2147483647 of the subtype integer of this expression are given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:890..893: error[DT0438]: value '0' of the subtype bit of this expression is given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:944..951: error[DT0438]: value 1 of the subtype integer range 0 to 1 of this expression is given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:1105..1106: warning[DT0406]: index 5 is outside the index range 1 to 4: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:1126..1132: warning[DT0406]: slice 4 to 5 is outside the index range 1 to 4: executing this is an error (LRM 8.5)
-- CHECK-NEXT: t.vhd:1156..1161: warning[DT0401]: value of length 3 does not match the length 4 of bit_vector: executing this is an error (LRM 10.6.2)
-- CHECK-NEXT: t.vhd:1174..1175: warning[DT0400]: value 2 is outside the range 0 to 1 of integer: executing this is an error (LRM 10.6.2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end entity;

architecture a of e is
begin
  process
    type rec is record
      b : bit;
      n : natural range 0 to 1;
    end record;
    type vector_ptr is access bit_vector;
    type word_ptr is access bit_vector(1 to 4);
    type integer_ptr is access integer;
    type rec_ptr is access rec;
    variable p : vector_ptr;
    variable w : word_ptr;
    variable i : integer_ptr;
    variable r : rec_ptr;
  begin
    case p(3) is
      when '0' => null;
    end case;
    case p.all(1) is
      when '0' | '1' => null;
    end case;
    case p(0 to 1) is
      when "00" => null;
    end case;
    case w.all is
      when "0000" => null;
      when "011" => null;
      when others => null;
    end case;
    case i.all is
      when 0 to 5 => null;
      when others => null;
    end case;
    case i.all is
      when integer'low to -1 => null;
    end case;
    case r.b is
      when '1' => null;
    end case;
    case r.all.n is
      when 0 => null;
    end case;
    case r.n is
      when 0 => null;
      when 1 => null;
    end case;
    p(7) := '1';
    w(4) := '1';
    w(5) := '1';
    w.all(4 to 5) := "00";
    w.all := "111";
    r.n := 2;
    i.all := 2;
    wait;
  end process;
end architecture;
