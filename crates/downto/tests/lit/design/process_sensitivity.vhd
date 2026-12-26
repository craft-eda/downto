-- What resumes a process: the names of its sensitivity list as written, the
-- names `all` stands for, each once, or nothing but its own wait
-- statements (DS-8, LRM 10.2, 11.3). The set of `all` has the signals read
-- in every statement, with static names as far as they go, and not those
-- only assigned.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process listed in block 0: process on list clk, v(1), p.hi, w(2 downto 1), rst'transaction at
-- CHECK-NEXT: process waits in block 0: process at
-- CHECK-NEXT: wait on clk
-- CHECK-NEXT: process nothing in block 0: postponed process on nothing at
-- CHECK-NEXT: q(0) <= '1'
-- CHECK-NEXT: process everything in block 0: process on b, v(1), rst, p.lo, w, n, i, v at
-- CHECK-NEXT: variable k : type 1 at
-- CHECK-NEXT: if b
-- CHECK-NEXT: q(1) <= (v(1) and v(1)) : type 7
-- CHECK-NEXT: elsif (rst = '1') : type 8
-- CHECK-NEXT: case p.lo
-- CHECK-NEXT: when "00" (0 to 1)
-- CHECK-NEXT: q(2) <= w(n)
-- CHECK-NEXT: when others
-- CHECK-NEXT: null
-- CHECK-NEXT: for j : type 9 in 0 to i loop at
-- CHECK-NEXT: k := j
-- CHECK-NEXT: t(k) <= v(j)
-- FILE: t.vhd
entity top is
  port (clk, rst : in bit; v, w : in bit_vector(3 downto 0); n : in natural);
end entity;
architecture rtl of top is
  type pair is record
    lo, hi : bit_vector(1 downto 0);
  end record;
  signal p : pair;
  signal q, t : bit_vector(3 downto 0);
  signal b : boolean;
  signal i : natural;
  constant first : natural := 1;
begin
  listed : process (clk, v(first), p.hi, w(2 downto 1), rst'transaction)
  begin
  end process;
  waits : process
  begin
    wait on clk;
  end process;
  nothing : postponed process (all)
  begin
    q(0) <= '1';
  end process;
  everything : process (all)
    variable k : natural;
  begin
    if b then
      q(first) <= v(first) and v(first);
    elsif rst = '1' then
      case p.lo is
        when "00" => q(2) <= w(n);
        when others => null;
      end case;
    end if;
    for j in 0 to i loop
      k := j;
      t(k) <= v(j);
    end loop;
  end process;
end architecture;
