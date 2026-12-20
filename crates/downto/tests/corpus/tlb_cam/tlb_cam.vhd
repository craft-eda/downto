-- Fully associative, software-refilled TLB. Lookup is combinational; insert
-- and flush take effect on the clock edge. Replacement is round robin over
-- invalid entries first.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library mmu_lib;
use mmu_lib.tlb_pkg.all;

entity tlb_cam is
  generic (
    ENTRIES : positive := 8
  );
  port (
    clk        : in  std_ulogic;
    rst        : in  std_ulogic;
    -- lookup
    va         : in  vaddr_t;
    asid       : in  asid_t;
    kind       : in  access_kind_t;
    user_mode  : in  boolean;
    pa         : out vaddr_t;
    fault      : out fault_t;
    hit_index  : out natural;
    -- maintenance
    insert     : in  std_ulogic;
    new_entry  : in  tlb_entry_t;
    flush_all  : in  std_ulogic;
    flush_asid : in  std_ulogic;
    occupancy  : out natural
  );
end entity tlb_cam;

architecture rtl of tlb_cam is
  signal table : tlb_array(0 to ENTRIES - 1) := (others => EMPTY_ENTRY);
  signal rover : natural range 0 to ENTRIES - 1 := 0;
begin
  lookup : process (all) is
    variable found : boolean;
  begin
    found     := false;
    fault     <= fault_miss;
    hit_index <= 0;
    pa        <= (others => '0');
    scan : for i in table'range loop
      next scan when not matches(table(i), asid, va);
      found     := true;
      hit_index <= i;
      pa        <= physical(table(i), va);
      fault     <= check(table(i).perm, kind, user_mode);
      exit scan;
    end loop scan;
  end process lookup;

  maintain : process (clk) is
    variable slot : natural;
    variable used : natural;
  begin
    if rising_edge(clk) then
      if rst = '1' or flush_all = '1' then
        table <= (others => EMPTY_ENTRY);
        rover <= 0;
      elsif flush_asid = '1' then
        for i in table'range loop
          if not table(i).global and table(i).asid = asid then
            table(i).valid <= false;
          end if;
        end loop;
      elsif insert = '1' then
        slot := rover;
        free : for i in table'range loop
          if not table(i).valid then
            slot := i;
            exit free;
          end if;
        end loop free;
        table(slot) <= new_entry;
        rover <= (rover + 1) mod ENTRIES;
      end if;
    end if;
  end process maintain;

  count : process (table) is
    variable n : natural;
  begin
    n := 0;
    for i in table'range loop
      if table(i).valid then
        n := n + 1;
      end if;
    end loop;
    occupancy <= n;
  end process count;
end architecture rtl;
