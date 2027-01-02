-- An aggregate with an element outside the slice it is assigned to, with a part in
-- the other direction or with another number of elements is an error, and the
-- process is refused. The choice n in the last process has no static value, so the
-- aggregate has an open index range (type 7) and is converted to the subtype of
-- each slice (WS-9, LRM 9.3.3.3, 10.5.2.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK: type 7: std.standard.bit_vector array (type 0 range <>) of type 1
-- CHECK-NEXT: type 8: std.standard.bit_vector array (type 0 range 1 downto 0) of type 1
-- CHECK-NEXT: type 9: std.standard.bit_vector array (type 0 range 0 to 2) of type 1
-- CHECK-NEXT: port d : in type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port a : in type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port b : in type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port n : in type 3, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port w : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port x : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port y : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port z : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port o : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: type 10: std.standard.bit_vector array (type 0 range 0 downto 0) of type 1
-- CHECK-NEXT: type 11: std.standard.bit_vector array (type 0 range 1 downto 1) of type 1
-- CHECK-NEXT: type 12: std.standard.bit_vector array (type 0 range 2 downto 2) of type 1
-- CHECK-NEXT: type 13: std.standard.bit_vector array (type 0 range 3 downto 3) of type 1
-- CHECK-NEXT: expr 2 : type 7 = (n => a)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: an aggregate has an element outside the index range of the slice it is assigned to, which is an error (LRM 9.3.3.3)
-- CHECK-NEXT: without item: w
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: an aggregate has an element outside the index range of the slice it is assigned to, which is an error (LRM 9.3.3.3)
-- CHECK-NEXT: without item: x
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a value with 3 elements is assigned to a slice with 2, which is an error (LRM 10.5.2.2, 10.6.2.2)
-- CHECK-NEXT: without item: y
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a slice with the direction downto has an aggregate with a part of the other direction as its value, which is an error (LRM 9.3.3.3)
-- CHECK-NEXT: without item: z
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1, 2, 3
-- CHECK-NEXT: item 0: assign o(3 downto 3) : type 13, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 2 as type 13
-- CHECK-NEXT: item 1: assign o(2 downto 2) : type 12, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 2 as type 12
-- CHECK-NEXT: item 2: assign o(1 downto 1) : type 11, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 2 as type 11
-- CHECK-NEXT: item 3: assign o(0 downto 0) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 2 as type 10
-- CHECK-NEXT: sources of w: process 0; unresolved
-- CHECK-NEXT: sources of x: process 1; unresolved
-- CHECK-NEXT: sources of y: process 2; unresolved
-- CHECK-NEXT: sources of z: process 3; unresolved
-- CHECK-NEXT: sources of o: item 0, item 1, item 2, item 3; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of w has no item: an aggregate has an element outside the index range of the slice it is assigned to, which is an error (LRM 9.3.3.3) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of x has no item: an aggregate has an element outside the index range of the slice it is assigned to, which is an error (LRM 9.3.3.3) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of y has no item: a value with 3 elements is assigned to a slice with 2, which is an error (LRM 10.5.2.2, 10.6.2.2) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of z has no item: a slice with the direction downto has an aggregate with a part of the other direction as its value, which is an error (LRM 9.3.3.3) (in work.top(rtl))
-- FILE: t.vhd
entity top is
  port (d : in bit_vector(3 downto 0); a, b : in bit; n : in natural range 0 to 3; w, x, y, z, o : out bit_vector(3 downto 0));
end entity;
architecture rtl of top is
begin
  process (all)
  begin
    w <= d;
    for i in 0 to 1 loop
      if b = '1' then
        w(i * 2 + 1 downto i * 2) <= (1 => a, others => b);
      end if;
    end loop;
  end process;
  process (all)
  begin
    x <= d;
    for i in 0 to 1 loop
      x(i * 2 + 1 downto i * 2) <= (a, b, d(1 downto 0), others => b);
    end loop;
  end process;
  process (all)
  begin
    y <= d;
    for i in 0 to 1 loop
      y(i * 2 + 1 downto i * 2) <= (a, b, a);
    end loop;
  end process;
  process (all)
  begin
    z <= d;
    for i in 0 to 1 loop
      z(i * 2 + 1 downto i * 2) <= (i * 2 to i * 2 + 1 => d(1 downto 0));
    end loop;
  end process;
  process (a, n)
  begin
    for i in 0 to 3 loop
      o(i downto i) <= (n => a);
    end loop;
  end process;
end architecture;
