-- The attributes that a process gives its variables, constants, types and the
-- labels of its statements, at any depth (DS-5, LRM 7.2, 10.1). The declarative
-- part of a process is elaborated for each block that has it (LRM 14.5.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: attribute work.top(rtl).n of variable v in block 1 : type 1 = 0 at
-- CHECK-NEXT: attribute work.top(rtl).n of constant c in block 1 : type 1 = 1 at
-- CHECK-NEXT: attribute work.top(rtl).n of work.top(rtl).g.p.t : type 1 = 2 at
-- CHECK-NEXT: attribute work.top(rtl).n of statement outer : type 1 = 3 at
-- CHECK-NEXT: attribute work.top(rtl).n of statement inner : type 1 = 3 at
-- CHECK-NEXT: attribute work.top(rtl).n of variable v in block 2 : type 1 = 1 at
-- CHECK-NEXT: attribute work.top(rtl).n of constant c in block 2 : type 1 = 11 at
-- CHECK-NEXT: attribute work.top(rtl).n of work.top(rtl).g.p.t : type 1 = 2 at
-- CHECK-NEXT: attribute work.top(rtl).n of statement outer : type 1 = 13 at
-- CHECK-NEXT: attribute work.top(rtl).n of statement inner : type 1 = 13 at
-- CHECK-NOT: attribute work
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  attribute n : integer;
begin
  g : for i in 0 to 1 generate
    p : process
      variable v : integer := 0;
      constant c : integer := i * 10;
      type t is (x, y);
      attribute n of v : variable is i;
      attribute n of c : constant is c + 1;
      attribute n of t : type is 2;
      attribute n of outer, inner : label is c + 3;
    begin
      outer : for j in 0 to 3 loop
        if v = j then
          inner : v := v + 1;
        end if;
      end loop;
      wait;
    end process;
  end generate;
end architecture;
