-- A bound of an integer, physical or floating type definition must be
-- locally static (LRM 5.2.3.1, 5.2.4.1, 5.2.5.1, 9.4.2). A call of a
-- declared function there is reported by typing (DT0386), and evaluation
-- does not run it for that bound, so the failed assertion inside the
-- function gives no second diagnostic at the same place. The index range
-- of an array type need not be locally static: the same call there runs,
-- and its failure is reported at the call (DT0411).
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:278..282: error[DT0386]: a bound of an integer type definition
-- CHECK-NOT: DT041
-- CHECK: t.vhd:308..312: error[DT0386]: a bound of an integer type definition
-- CHECK-NOT: DT041
-- CHECK: t.vhd:338..342: error[DT0386]: a bound of a physical type definition
-- CHECK-NOT: DT041
-- CHECK: t.vhd:403..413: error[DT0386]: a bound of a floating type definition
-- CHECK-NOT: DT041
-- CHECK: t.vhd:441..445: error[DT0411]: assertion violation of severity failure
-- CHECK-NEXT: t.vhd:96..126: note: evaluation stopped here
-- CHECK-NOT: DT0
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  function f(x : integer) return integer is
  begin
    assert false severity failure;
    return x;
  end;
  function g(x : integer) return integer is
  begin
    assert false severity error;
    return x;
  end;
  type t1 is range 0 to f(1);
  type t2 is range 0 to g(1);
  type ph is range 0 to f(1)
    units
      u;
    end units;
  type fl is range 0.0 to real(f(1));
  type arr is array (0 to f(1)) of bit;
begin
end;
