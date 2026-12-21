-- Fills the insertion sorter with batches of keys, some with duplicates,
-- drains it and compares every popped entry with a heap-allocated sorted
-- list. Some batches interleave pushes and pops.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.textio.all;

library model_lib;
use model_lib.list_pkg.all;
use std.env.finish;

entity sorter_tb is
  generic (
    CELLS    : positive := 8;
    KEY_BITS : positive := 10;
    BATCHES  : positive := 12
  );
end entity sorter_tb;

architecture sim of sorter_tb is
  constant ID_BITS : positive := 8;
  constant PERIOD  : time     := 10 ns;

  signal clk, rst   : std_ulogic := '0';
  signal push, pop  : std_ulogic := '0';
  signal push_key   : unsigned(KEY_BITS - 1 downto 0) := (others => '0');
  signal push_id    : unsigned(ID_BITS - 1 downto 0)  := (others => '0');
  signal out_valid  : std_ulogic;
  signal out_key    : unsigned(KEY_BITS - 1 downto 0);
  signal out_id     : unsigned(ID_BITS - 1 downto 0);
  signal count      : natural range 0 to CELLS;
  signal full       : std_ulogic;
  signal stop_clock : boolean := false;
begin
  clk <= not clk after PERIOD / 2 when not stop_clock;

  dut : entity work.insertion_sorter
    generic map (CELLS => CELLS, KEY_BITS => KEY_BITS, ID_BITS => ID_BITS)
    port map (clk => clk, rst => rst, push => push, push_key => push_key, push_id => push_id,
              pop => pop, out_valid => out_valid, out_key => out_key, out_id => out_id,
              count => count, full => full);

  test : process is
    variable model   : node_ptr := null;
    variable next_id : natural  := 0;
    variable lcg     : natural  := 12345;
    variable size    : natural;
    variable key, id : natural;
    variable popped  : natural  := 0;

    procedure tick is
    begin
      wait until rising_edge(clk);
      wait for 1 ns;
    end procedure tick;

    procedure do_push (k : natural) is
    begin
      push     <= '1';
      push_key <= to_unsigned(k, KEY_BITS);
      push_id  <= to_unsigned(next_id mod 2 ** ID_BITS, ID_BITS);
      insert_sorted(model, k, next_id mod 2 ** ID_BITS);
      next_id := next_id + 1;
      tick;
      push <= '0';
    end procedure do_push;

    impure function model_size return natural is
      variable n : natural;
    begin
      length_of(model, n);
      return n;
    end function model_size;

    impure function model_sorted return boolean is
      variable ok : boolean;
    begin
      check_sorted(model, ok);
      return ok;
    end function model_sorted;

    procedure do_pop is
      variable msg : line;
    begin
      if out_valid = '0' then
        append_image(model, msg, limit => 6);
        report "sorter empty, model holds " & msg.all severity failure;
      end if;
      pop_front(model, key, id);
      assert to_integer(out_key) = key and to_integer(out_id) = id
        report "popped " & integer'image(to_integer(out_key)) & ":"
          & integer'image(to_integer(out_id)) & ", model " & integer'image(key) & ":"
          & integer'image(id)
        severity failure;
      pop <= '1';
      tick;
      pop    <= '0';
      popped := popped + 1;
    end procedure do_pop;

    impure function random (range_size : positive) return natural is
    begin
      lcg := (lcg * 75 + 74) mod 65537;
      return lcg mod range_size;
    end function random;
  begin
    rst <= '1';
    tick;
    tick;
    rst <= '0';
    tick;
    for batch in 1 to BATCHES loop
      size := 1 + random(CELLS);
      for n in 1 to size loop
        -- Small key ranges in even batches force duplicates.
        if batch mod 2 = 0 then
          do_push(random(4));
        else
          do_push(random(2 ** KEY_BITS));
        end if;
        assert count = model_size
          report "count " & integer'image(count) & " /= model " & integer'image(model_size)
          severity failure;
        -- Every third batch pops while it pushes.
        if batch mod 3 = 0 and n mod 2 = 0 then
          do_pop;
        end if;
      end loop;
      assert model_sorted severity failure;
      assert (full = '1') = (model_size = CELLS) report "full flag" severity failure;
      while model_size > 0 loop
        do_pop;
      end loop;
      assert out_valid = '0' and count = 0 report "sorter not empty after drain"
        severity failure;
    end loop;
    free_all(model);
    report integer'image(popped) & " entries sorted";
    report "list_sorter: PASS";
    stop_clock <= true;
    wait for PERIOD;
    finish;
  end process test;
end architecture sim;
