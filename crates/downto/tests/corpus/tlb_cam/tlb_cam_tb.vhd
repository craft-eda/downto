-- Software-refilled TLB test: a reference page table supplies entries on
-- every miss; translations, permission faults, ASID flushes and capacity
-- evictions are checked against it.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library mmu_lib;
use mmu_lib.tlb_pkg.all;

entity tlb_cam_tb is
  generic (
    ENTRIES  : positive := 8;
    PAGES    : positive := 12;
    ACCESSES : positive := 300
  );
end entity tlb_cam_tb;

architecture sim of tlb_cam_tb is
  signal clk        : std_ulogic := '0';
  signal rst        : std_ulogic := '1';
  signal va         : vaddr_t := (others => '0');
  signal asid       : asid_t := 0;
  signal kind       : access_kind_t := acc_load;
  signal user_mode  : boolean := false;
  signal pa         : vaddr_t;
  signal fault      : fault_t;
  signal hit_index  : natural;
  signal insert     : std_ulogic := '0';
  signal new_entry  : tlb_entry_t := EMPTY_ENTRY;
  signal flush_all  : std_ulogic := '0';
  signal flush_asid : std_ulogic := '0';
  signal occupancy  : natural;
  signal done       : boolean := false;

  -- Reference page table. Addresses with bit 31 set lie in global 2 MiB
  -- superpages; all others in per-ASID 4 KiB pages.
  function is_super(v : vaddr_t) return boolean is
  begin
    return v(31) = '1';
  end function is_super;

  function ref_perm(v : vaddr_t) return perm_t is
  begin
    return (read => true, write => v(12) = '0', exec => v(13) = '1', user => v(14) = '0');
  end function ref_perm;

  function ref_entry(a : asid_t; v : vaddr_t) return tlb_entry_t is
    variable p : unsigned(31 downto 0);
  begin
    if is_super(v) then
      p := unsigned(v) xor x"3A600000";
      return make_entry(0, v, std_ulogic_vector(p), page_2m, ref_perm(v), global => true);
    end if;
    p := unsigned(v) xor shift_left(to_unsigned(a * 16#1F3# + 1, 32), 12);
    return make_entry(asid => a, va => v, pa => std_ulogic_vector(p), perm => ref_perm(v));
  end function ref_entry;

  function page_va(page : natural; offset : natural := 0) return vaddr_t is
    variable v : vaddr_t := (others => '0');
  begin
    v(30 downto 26) := std_ulogic_vector(to_unsigned(page, 5));
    v(25 downto 23) := std_ulogic_vector(to_unsigned(page * 3 mod 8, 3));
    v(11 downto 0)  := std_ulogic_vector(to_unsigned(offset, 12));
    v(31) := '1' when page mod 5 = 4 else '0';
    return v;
  end function page_va;

  -- Which pages translate for ASIDs 1 to 3.
  type resident_t is array (0 to PAGES - 1, 1 to 3) of boolean;

  procedure pulse(signal s : out std_ulogic) is
  begin
    s <= '1';
    wait until rising_edge(clk);
    s <= '0';
    wait for 1 ns;
  end procedure pulse;

  procedure refill(signal   ins : out std_ulogic;
                   signal   ent : out tlb_entry_t;
                   constant e   : in  tlb_entry_t) is
  begin
    ent <= e;
    pulse(ins);
  end procedure refill;
begin
  clk <= not clk after 5 ns when not done else '0';

  dut : entity mmu_lib.tlb_cam
    generic map (ENTRIES => ENTRIES)
    port map (clk => clk, rst => rst, va => va, asid => asid, kind => kind,
              user_mode => user_mode, pa => pa, fault => fault, hit_index => hit_index,
              insert => insert, new_entry => new_entry, flush_all => flush_all,
              flush_asid => flush_asid, occupancy => occupancy);

  stimulus : process is
    variable state   : unsigned(15 downto 0) := x"ACE1";
    variable page    : natural;
    variable v       : vaddr_t;
    variable a       : asid_t;
    variable e       : tlb_entry_t;
    variable hits    : natural := 0;
    variable misses  : natural := 0;
    variable faults  : natural := 0;
    variable resident : resident_t;

    impure function rand(bound : positive) return natural is
    begin
      -- 16-bit Fibonacci LFSR, taps 16 14 13 11.
      for i in 1 to 5 loop
        state := state(14 downto 0) & (state(15) xor state(13) xor state(12) xor state(10));
      end loop;
      return to_integer(state) mod bound;
    end function rand;
  begin
    wait for 12 ns;
    rst <= '0';
    wait until rising_edge(clk);
    assert occupancy = 0 severity failure;

    for n in 1 to ACCESSES loop
      page := rand(PAGES);
      v := page_va(page, rand(4096));
      a := 1 + rand(3);
      va <= v;
      asid <= a;
      kind <= access_kind_t'val(rand(3));
      user_mode <= rand(2) = 1;
      wait for 1 ns;
      if fault = fault_miss then
        misses := misses + 1;
        refill(insert, new_entry, ref_entry(a, v));
        assert fault /= fault_miss report "miss after refill" severity failure;
      else
        hits := hits + 1;
      end if;
      e := ref_entry(a, v);
      assert pa = physical(e, v)
        report "translation of " & to_hstring(v) & ": " & to_hstring(pa) & " /= "
          & to_hstring(physical(e, v))
        severity failure;
      assert fault = check(e.perm, kind, user_mode)
        report "fault " & fault_t'image(fault) & " for perm " & to_string(e.perm)
        severity failure;
      if fault /= fault_none then
        faults := faults + 1;
      end if;
      assert occupancy <= ENTRIES severity failure;
    end loop;
    report "hits " & integer'image(hits) & " misses " & integer'image(misses)
      & " faults " & integer'image(faults);
    assert hits > 0 and misses > ENTRIES and faults > 0 severity failure;
    assert occupancy = ENTRIES report "TLB should be full" severity failure;

    -- Flushing ASID 2 keeps global entries and other ASIDs. Make global
    -- page 4 resident, record every resident translation, flush, and
    -- check that exactly the per-ASID entries of ASID 2 are gone.
    if PAGES > 4 then
      va <= page_va(4);
      asid <= 1;
      wait for 1 ns;
      if fault = fault_miss then
        refill(insert, new_entry, ref_entry(1, page_va(4)));
      end if;
    end if;
    for p in 0 to PAGES - 1 loop
      for a in resident'range(2) loop
        va <= page_va(p);
        asid <= a;
        wait for 1 ns;
        resident(p, a) := fault /= fault_miss;
      end loop;
    end loop;
    assert PAGES <= 4 or resident(4, 1) report "global page 4 not resident" severity failure;
    asid <= 2;
    pulse(flush_asid);
    for p in 0 to PAGES - 1 loop
      v := page_va(p);
      for a in resident'range(2) loop
        va <= v;
        asid <= a;
        wait for 1 ns;
        assert (fault /= fault_miss) = (resident(p, a) and (is_super(v) or a /= 2))
          report "page " & integer'image(p) & " ASID " & integer'image(a) & ": resident "
            & boolean'image(resident(p, a)) & " before flushing ASID 2, "
            & boolean'image(fault /= fault_miss) & " after"
          severity failure;
      end loop;
    end loop;

    pulse(flush_all);
    assert occupancy = 0 report "flush all left entries" severity failure;
    assert to_string(ALL_PERM) = "rwxu" and to_string(NO_PERM) = "----" severity failure;
    report "tlb_cam: PASS";
    done <= true;
    wait for 10 ns;
    std.env.finish;
  end process stimulus;
end architecture sim;
