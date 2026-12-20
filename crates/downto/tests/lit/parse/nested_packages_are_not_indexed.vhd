entity e is end;
architecture a of e is
begin
  p: process
    package inner is
      constant c : integer := 1;
    end package inner;
  begin
    wait;
  end process;
  b: block
    package helper is
      function twice(x : integer) return integer;
    end package;
    package body helper is
      function twice(x : integer) return integer is
      begin
        return 2 * x;
      end function;
    end package body;
  begin
  end block b;
  g: for i in 0 to 1 generate
    package local is
    end package;
  begin
  end generate g;
end architecture a;
-- RUN: downto parse %s 2>&1 | FileCheck %s
-- CHECK-NOT: Package
-- CHECK: 0..16 Entity e
-- CHECK-NEXT: 17..560 Architecture a of e
-- CHECK-NOT: Package
-- CHECK-NOT: error
