-- Under --strict an index constraint on a subtype that constrains only
-- its element (q over p), and a record constraint that closes an element
-- whose element a record constraint of the mark constrains (r2 over r1,
-- through the array type a2), form fully constrained subtypes that are
-- static only by the default reading: read literally, LRM 9.4.2 forms a
-- static array or record subtype only from an unconstrained type (LRM
-- 5.1), so each choice is DT0913. Subtypes constrained in one step (r,
-- a3) are not reported. In the default mode none is reported
-- (static/diag_static_index_constraint_after_open_element.vhd,
-- static/diag_static_record_element_constrained_in_two_steps.vhd).
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:531..544: error[DT0913]: this choice is locally static only because a subtype whose constraint is imposed on a type mark that is already constrained counts as static, as the subtype of q is not locally static; read literally, LRM 9.4.2 and 9.4.3 form a static array or record subtype only by imposing a static constraint on an unconstrained type (LRM 5.1, 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:600..614: error[DT0913]: this choice is locally static only because a subtype whose constraint is imposed on a type mark that is already constrained counts as static, as the subtype of a2 is not locally static; read literally, LRM 9.4.2 and 9.4.3 form a static array or record subtype only by imposing a static constraint on an unconstrained type (LRM 5.1, 9.4.2, 10.9)
-- CHECK-NOT: error
-- FILE: t.vhd
entity b1 is end;
architecture a of b1 is
  type u2 is array (natural range <>) of bit_vector;
  subtype p is u2(open)(3 downto 0);
  subtype q is p(0 to 1);
  subtype r is u2(0 to 1)(3 downto 0);
  type rr is record f : u2; end record;
  subtype r1 is rr(f(open)(3 downto 0));
  subtype r2 is r1(f(0 to 1));
  subtype r3 is rr(f(0 to 1)(3 downto 0));
  type a2 is array (0 to 1) of r2;
  type a3 is array (0 to 1) of r3;
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when r'length => null;
      when q'length + 10 => null;
      when a3'length + 20 => null;
      when a2'length + 30 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
