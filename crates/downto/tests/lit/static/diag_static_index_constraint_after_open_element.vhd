-- `(open)` with an element constraint over an unbounded array type leaves
-- the index ranges open and closes the element (LRM 5.3.2.2, 6.3): p is
-- open in its index ranges alone, so the index constraint of q closes it,
-- and q is fully constrained (LRM 5.1). By default it is as static as its
-- constraint and its mark, so q'length is locally static, as r'length is
-- (LRM 9.4.2 f, 10.9); under --strict it is DT0913. Where the element
-- constraint leaves an element open (p3 over an array of arrays of
-- arrays), the index constraint does not close it (q3), and q3'length is
-- only globally static (LRM 9.4.2, 9.4.3).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.b1 entity t.vhd
-- CHECK-NEXT: work.b1(a) architecture t.vhd
-- CHECK-NEXT:   type u2 : subtype none
-- CHECK-NEXT:   type u3 : subtype none
-- CHECK-NEXT:   subtype p : subtype none
-- CHECK-NEXT:   164..174 3 downto 0 : local
-- CHECK-NEXT:   164..165 3 : local
-- CHECK-NEXT:   173..174 0 : local
-- CHECK-NEXT:   subtype q : subtype local
-- CHECK-NEXT:   194..200 0 to 1 : local
-- CHECK-NEXT:   194..195 0 : local
-- CHECK-NEXT:   199..200 1 : local
-- CHECK-NEXT:   subtype r : subtype local
-- CHECK-NEXT:   221..227 0 to 1 : local
-- CHECK-NEXT:   221..222 0 : local
-- CHECK-NEXT:   226..227 1 : local
-- CHECK-NEXT:   229..239 3 downto 0 : local
-- CHECK-NEXT:   229..230 3 : local
-- CHECK-NEXT:   238..239 0 : local
-- CHECK-NEXT:   subtype p3 : subtype none
-- CHECK-NEXT:   267..273 0 to 1 : local
-- CHECK-NEXT:   267..268 0 : local
-- CHECK-NEXT:   272..273 1 : local
-- CHECK-NEXT:   subtype q3 : subtype none
-- CHECK-NEXT:   295..301 0 to 2 : local
-- CHECK-NEXT:   295..296 0 : local
-- CHECK-NEXT:   300..301 2 : local
-- CHECK-NEXT:   subtype r3 : subtype local
-- CHECK-NEXT:   323..329 0 to 2 : local
-- CHECK-NEXT:   323..324 0 : local
-- CHECK-NEXT:   328..329 2 : local
-- CHECK-NEXT:   337..347 3 downto 0 : local
-- CHECK-NEXT:   337..338 3 : local
-- CHECK-NEXT:   346..347 0 : local
-- CHECK-NEXT:   394..395 0 : local
-- CHECK-NEXT:   414..415 n : none
-- CHECK-NEXT:   430..438 r'length : local
-- CHECK-NEXT:   459..472 q'length + 10 : local
-- CHECK-NEXT:   459..467 q'length : local
-- CHECK-NEXT:   470..472 10 : local
-- CHECK-NEXT:   493..507 q3'length + 20 : global
-- CHECK-NEXT:   493..502 q3'length : global
-- CHECK-NEXT:   505..507 20 : local
-- CHECK-NEXT:   528..542 r3'length + 30 : local
-- CHECK-NEXT:   528..537 r3'length : local
-- CHECK-NEXT:   540..542 30 : local
-- CHECK-NEXT: t.vhd:493..507: error[DT0386]: this choice is only globally static, as the subtype of q3 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity b1 is end;
architecture a of b1 is
  type u2 is array (natural range <>) of bit_vector;
  type u3 is array (natural range <>) of u2;
  subtype p is u2(open)(3 downto 0);
  subtype q is p(0 to 1);
  subtype r is u2(0 to 1)(3 downto 0);
  subtype p3 is u3(open)(0 to 1);
  subtype q3 is p3(0 to 2);
  subtype r3 is p3(0 to 2)(open)(3 downto 0);
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when r'length => null;
      when q'length + 10 => null;
      when q3'length + 20 => null;
      when r3'length + 30 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
