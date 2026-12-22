-- An element constraint makes the element subtype of an array subtype as
-- static as its ranges, and a constant of an array type whose element
-- subtype is open takes its element subtype from its initial value, so
-- 'ELEMENT of an object of either is locally static only when those are
-- (LRM 5.3.2.2, 9.4.2 f, 10.9, 16.2.3).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.ec entity t.vhd
-- CHECK-NEXT:   generic w : global subtype local
-- CHECK-NEXT:   40..41 4 : local
-- CHECK-NEXT: work.ec(a) architecture t.vhd
-- CHECK-NEXT:   type uu : subtype none
-- CHECK-NEXT:   subtype lc : subtype local
-- CHECK-NEXT:   145..151 0 to 1 : local
-- CHECK-NEXT:   145..146 0 : local
-- CHECK-NEXT:   150..151 1 : local
-- CHECK-NEXT:   153..159 0 to 3 : local
-- CHECK-NEXT:   153..154 0 : local
-- CHECK-NEXT:   158..159 3 : local
-- CHECK-NEXT:   subtype gc : subtype global
-- CHECK-NEXT:   181..187 0 to 1 : local
-- CHECK-NEXT:   181..182 0 : local
-- CHECK-NEXT:   186..187 1 : local
-- CHECK-NEXT:   189..199 0 to w - 1 : global
-- CHECK-NEXT:   189..190 0 : local
-- CHECK-NEXT:   194..199 w - 1 : global
-- CHECK-NEXT:   194..195 w : global
-- CHECK-NEXT:   198..199 1 : local
-- CHECK-NEXT:   constant v : global subtype global
-- CHECK-NEXT:   228..242 w - 1 downto 0 : global
-- CHECK-NEXT:   228..233 w - 1 : global
-- CHECK-NEXT:   228..229 w : global
-- CHECK-NEXT:   232..233 1 : local
-- CHECK-NEXT:   241..242 0 : local
-- CHECK-NEXT:   247..262 (others => '0') : local
-- CHECK-NEXT:   258..261 '0' : local
-- CHECK-NEXT:   constant cl : local subtype local
-- CHECK-NEXT:   286..297 (0 => x"1") : local
-- CHECK-NEXT:   287..288 0 : local
-- CHECK-NEXT:   292..296 x"1" : local
-- CHECK-NEXT:   constant cg : global subtype global
-- CHECK-NEXT:   321..329 (0 => v) : global
-- CHECK-NEXT:   322..323 0 : local
-- CHECK-NEXT:   327..328 v : global
-- CHECK-NEXT:   411..412 0 : local
-- CHECK-NEXT:   431..432 n : none
-- CHECK-NEXT:   447..464 sl'element'length : local
-- CHECK-NEXT:   485..506 sg'element'length + 1 : global
-- CHECK-NEXT:   485..502 sg'element'length : global
-- CHECK-NEXT:   505..506 1 : local
-- CHECK-NEXT:   527..548 cl'element'length + 2 : local
-- CHECK-NEXT:   527..544 cl'element'length : local
-- CHECK-NEXT:   547..548 2 : local
-- CHECK-NEXT:   569..590 cg'element'length + 3 : global
-- CHECK-NEXT:   569..586 cg'element'length : global
-- CHECK-NEXT:   589..590 3 : local
-- CHECK-NEXT: t.vhd:485..506: error[DT0386]: this choice is only globally static, as the subtype sg'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:569..590: error[DT0386]: this choice is only globally static, as the subtype cg'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity ec is
  generic (w : positive := 4);
end;
architecture a of ec is
  type uu is array (natural range <>) of bit_vector;
  subtype lc is uu(0 to 1)(0 to 3);
  subtype gc is uu(0 to 1)(0 to w - 1);
  constant v : bit_vector(w - 1 downto 0) := (others => '0');
  constant cl : uu := (0 => x"1");
  constant cg : uu := (0 => v);
  signal sl : lc;
  signal sg : gc;
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when sl'element'length => null;
      when sg'element'length + 1 => null;
      when cl'element'length + 2 => null;
      when cg'element'length + 3 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
