-- Record aggregates by position, by name and with others (LRM 9.3.3.2),
-- and array aggregates (9.3.3.3): the index range of a positional
-- aggregate starts at the left bound of the context subtype, or else of
-- the index subtype, that of a named aggregate runs from its smallest to
-- its largest choice in the direction of the context or of the index
-- subtype, and an aggregate with others takes the index range of its
-- context. A range choice or positional association may give a value of
-- the aggregate type. Multidimensional aggregates are written as
-- subaggregates, or as strings for the last dimension. An aggregate as an
-- element of an array of composites is typed as an element (decision
-- 0020). A record others gives only the elements not named before it, and
-- an element aggregate with others takes the element subtype of a
-- constrained record as its context. NVC 1.23.1 and GHDL 6.1.0 give the
-- same values and bounds.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   constant work.p.r_pos = (a => 3, b => "1010" (3 downto 0), c => true)
-- CHECK-NEXT:   constant work.p.r_named = (a => -1, b => "1111" (3 downto 0), c => false)
-- CHECK-NEXT:   constant work.p.r_mixed = (x => 1, y => 2)
-- CHECK-NEXT:   constant work.p.r_two = (x => 5, y => 5)
-- CHECK-NEXT:   constant work.p.r_rest = (x => 9, y => 9)
-- CHECK-NEXT:   constant work.p.v_pos = "101" (0 to 2)
-- CHECK-NEXT:   constant work.p.v_ctx = "101" (7 downto 5)
-- CHECK-NEXT:   constant work.p.v_named = "011" (1 to 3)
-- CHECK-NEXT:   constant work.p.v_down = "110" (3 downto 1)
-- CHECK-NEXT:   constant work.p.v_range = "1110" (0 to 3)
-- CHECK-NEXT:   constant work.p.v_others = "01000" (0 to 4)
-- CHECK-NEXT:   constant work.p.v_pos_others = "11000" (0 to 4)
-- CHECK-NEXT:   constant work.p.v_slice = "101" (1 to 3)
-- CHECK-NEXT:   constant work.p.v_cat = "abcde" (1 to 5)
-- CHECK-NEXT:   constant work.p.s_others = "zzz" (1 to 3)
-- CHECK-NEXT:   type work.p.int_vec = array (<>)
-- CHECK-NEXT:   constant work.p.iv = (10, 20, 30) (0 to 2)
-- CHECK-NEXT:   constant work.p.iv_elem = 20
-- CHECK-NEXT:   type work.p.mat = array (0 to 1, 0 to 2)
-- CHECK-NEXT:   constant work.p.m_pos = (1, 2, 3, 4, 5, 6) (0 to 1) (0 to 2)
-- CHECK-NEXT:   constant work.p.m_others = (0, 0, 0, 0, 0, 0) (0 to 1) (0 to 2)
-- CHECK-NEXT:   constant work.p.m_named = (9, 9, 9, 7, 8, 8) (0 to 1) (0 to 2)
-- CHECK-NEXT:   constant work.p.m_elem = 6
-- CHECK-NEXT:   type work.p.cmat = array (<>, <>)
-- CHECK-NEXT:   constant work.p.cm = "abcd" (0 to 1) (0 to 1)
-- CHECK-NEXT:   type work.p.rec_vec = array (<>)
-- CHECK-NEXT:   constant work.p.rv = ((x => 1, y => 2), (x => 3, y => 4)) (0 to 1)
-- CHECK-NEXT:   constant work.p.rv_field = 4
-- CHECK-NEXT:   type work.p.bv_vec = array (0 to 1)
-- CHECK-NEXT:   constant work.p.bvv = ("1111" (3 downto 0), "1111" (3 downto 0)) (0 to 1)
-- CHECK-NEXT:   constant work.p.q = "111" (0 to 2)
-- CHECK-NEXT: work.r package t.vhd
-- CHECK-NEXT:   constant work.r.named_others = (a => 1, b => 0)
-- CHECK-NEXT:   constant work.r.hinted = (f => "1111" (3 downto 0))
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type rec is record
    a : integer;
    b : bit_vector(3 downto 0);
    c : boolean;
  end record;
  constant r_pos : rec := (3, "1010", true);
  constant r_named : rec := (c => false, a => -1, b => x"F");
  type pair is record
    x, y : natural;
  end record;
  constant r_mixed : pair := (1, y => 2);
  constant r_two : pair := (x | y => 5);
  constant r_rest : pair := (others => 9);
  constant v_pos : bit_vector := ('1', '0', '1');
  constant v_ctx : bit_vector(7 downto 5) := ('1', '0', '1');
  constant v_named : bit_vector := (3 => '1', 1 => '0', 2 => '1');
  constant v_down : bit_vector(3 downto 1) := (3 => '1', 1 => '0', 2 => '1');
  constant v_range : bit_vector := (0 to 2 => '1', 3 => '0');
  constant v_others : bit_vector(0 to 4) := (1 => '1', others => '0');
  constant v_pos_others : bit_vector(0 to 4) := ('1', '1', others => '0');
  constant v_slice : bit_vector := (1 to 2 => "10", 3 => '1');
  constant v_cat : string := ("ab", 'c', "de");
  constant s_others : string(1 to 3) := (others => 'z');
  type int_vec is array (natural range <>) of integer;
  constant iv : int_vec := (10, 20, 30);
  constant iv_elem : integer := iv(1);
  type mat is array (0 to 1, 0 to 2) of integer;
  constant m_pos : mat := ((1, 2, 3), (4, 5, 6));
  constant m_others : mat := (others => (others => 0));
  constant m_named : mat := (1 => (0 => 7, others => 8), 0 => (others => 9));
  constant m_elem : integer := m_pos(1, 2);
  type cmat is array (natural range <>, natural range <>) of character;
  constant cm : cmat := ("ab", "cd");
  type rec_vec is array (natural range <>) of pair;
  constant rv : rec_vec := ((1, 2), (3, 4));
  constant rv_field : natural := rv(1).y;
  type bv_vec is array (0 to 1) of bit_vector(3 downto 0);
  constant bvv : bv_vec := (others => (others => '1'));
  constant q : bit_vector := bit_vector'(2 downto 0 => '1');
end package;
package r is
  type pair is record
    a, b : integer;
  end record;
  constant named_others : pair := (a => 1, others => 0);
  type word is record
    f : bit_vector;
  end record;
  subtype word4 is word(f(3 downto 0));
  constant hinted : word4 := (f => (others => '1'));
end package;
