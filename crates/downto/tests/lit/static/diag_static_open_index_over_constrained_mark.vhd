-- An index constraint (open) keeps the index ranges of the subtype its
-- mark denotes (LRM 5.3.2.2): over a mark whose index ranges are given, a
-- subtype whose element constraint closes its elements is fully
-- constrained, at the outermost level (d, dg) and in element constraints
-- (f3, f4). By default it is as static as its constraints and its mark,
-- as common practice reads it; read literally, LRM 9.4.2 forms a locally
-- static array subtype only from an index constraint imposed on an
-- unconstrained array type, so (open) in its place is not one (a strict
-- mode row, not checked here). A subtype that leaves an element open is
-- not static (c, d3). A subtype declared by a chain of 'ELEMENT has the
-- class of the element subtype it denotes (nl, ng; LRM 16.2.3). The
-- globally static ones are reported as case choices (LRM 9.4.2, 10.9).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT:   generic g : global subtype local
-- CHECK-NEXT:   38..39 3 : local
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   type u2 : subtype none
-- CHECK-NEXT:   type u3 : subtype none
-- CHECK-NEXT:   subtype xl : subtype local
-- CHECK-NEXT:   187..193 0 to 0 : local
-- CHECK-NEXT:   187..188 0 : local
-- CHECK-NEXT:   192..193 0 : local
-- CHECK-NEXT:   195..201 0 to 1 : local
-- CHECK-NEXT:   195..196 0 : local
-- CHECK-NEXT:   200..201 1 : local
-- CHECK-NEXT:   203..213 3 downto 0 : local
-- CHECK-NEXT:   203..204 3 : local
-- CHECK-NEXT:   212..213 0 : local
-- CHECK-NEXT:   subtype xg : subtype global
-- CHECK-NEXT:   235..241 0 to 0 : local
-- CHECK-NEXT:   235..236 0 : local
-- CHECK-NEXT:   240..241 0 : local
-- CHECK-NEXT:   243..249 0 to 1 : local
-- CHECK-NEXT:   243..244 0 : local
-- CHECK-NEXT:   248..249 1 : local
-- CHECK-NEXT:   251..261 g downto 0 : global
-- CHECK-NEXT:   251..252 g : global
-- CHECK-NEXT:   260..261 0 : local
-- CHECK-NEXT:   subtype nl : subtype local
-- CHECK-NEXT:   subtype ng : subtype global
-- CHECK-NEXT:   subtype c : subtype none
-- CHECK-NEXT:   354..360 0 to 1 : local
-- CHECK-NEXT:   354..355 0 : local
-- CHECK-NEXT:   359..360 1 : local
-- CHECK-NEXT:   subtype d : subtype local
-- CHECK-NEXT:   386..396 3 downto 0 : local
-- CHECK-NEXT:   386..387 3 : local
-- CHECK-NEXT:   395..396 0 : local
-- CHECK-NEXT:   subtype cg : subtype none
-- CHECK-NEXT:   418..424 0 to g : global
-- CHECK-NEXT:   418..419 0 : local
-- CHECK-NEXT:   423..424 g : global
-- CHECK-NEXT:   subtype dg : subtype global
-- CHECK-NEXT:   452..462 3 downto 0 : local
-- CHECK-NEXT:   452..453 3 : local
-- CHECK-NEXT:   461..462 0 : local
-- CHECK-NEXT:   subtype d3 : subtype none
-- CHECK-NEXT:   484..490 0 to 0 : local
-- CHECK-NEXT:   484..485 0 : local
-- CHECK-NEXT:   489..490 0 : local
-- CHECK-NEXT:   492..498 0 to 1 : local
-- CHECK-NEXT:   492..493 0 : local
-- CHECK-NEXT:   497..498 1 : local
-- CHECK-NEXT:   subtype f3 : subtype local
-- CHECK-NEXT:   532..542 3 downto 0 : local
-- CHECK-NEXT:   532..533 3 : local
-- CHECK-NEXT:   541..542 0 : local
-- CHECK-NEXT:   subtype f4 : subtype global
-- CHECK-NEXT:   576..586 g downto 0 : global
-- CHECK-NEXT:   576..577 g : global
-- CHECK-NEXT:   585..586 0 : local
-- CHECK-NEXT:   633..634 0 : local
-- CHECK-NEXT:   653..654 n : none
-- CHECK-NEXT:   669..678 nl'length : local
-- CHECK-NEXT:   699..713 ng'length + 10 : global
-- CHECK-NEXT:   699..708 ng'length : global
-- CHECK-NEXT:   711..713 10 : local
-- CHECK-NEXT:   734..747 d'length + 20 : local
-- CHECK-NEXT:   734..742 d'length : local
-- CHECK-NEXT:   745..747 20 : local
-- CHECK-NEXT:   768..782 dg'length + 30 : global
-- CHECK-NEXT:   768..777 dg'length : global
-- CHECK-NEXT:   780..782 30 : local
-- CHECK-NEXT:   803..833 f3'element'element'length + 40 : local
-- CHECK-NEXT:   803..828 f3'element'element'length : local
-- CHECK-NEXT:   831..833 40 : local
-- CHECK-NEXT:   854..884 f4'element'element'length + 50 : global
-- CHECK-NEXT:   854..879 f4'element'element'length : global
-- CHECK-NEXT:   882..884 50 : local
-- CHECK-NEXT: t.vhd:699..713: error[DT0386]: this choice is only globally static, as the subtype of ng is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:768..782: error[DT0386]: this choice is only globally static, as the subtype of dg is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:854..884: error[DT0386]: this choice is only globally static, as the subtype f4'element'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  generic (g : natural := 3);
end;
architecture a of e is
  type u2 is array (natural range <>) of bit_vector;
  type u3 is array (natural range <>) of u2;
  subtype xl is u3(0 to 0)(0 to 1)(3 downto 0);
  subtype xg is u3(0 to 0)(0 to 1)(g downto 0);
  subtype nl is xl'element'element;
  subtype ng is xg'element'element;
  subtype c is u2(0 to 1);
  subtype d is c(open)(3 downto 0);
  subtype cg is u2(0 to g);
  subtype dg is cg(open)(3 downto 0);
  subtype d3 is u3(0 to 0)(0 to 1);
  subtype f3 is d3(open)(open)(3 downto 0);
  subtype f4 is d3(open)(open)(g downto 0);
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when nl'length => null;
      when ng'length + 10 => null;
      when d'length + 20 => null;
      when dg'length + 30 => null;
      when f3'element'element'length + 40 => null;
      when f4'element'element'length + 50 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
