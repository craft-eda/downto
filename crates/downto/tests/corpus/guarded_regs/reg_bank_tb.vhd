-- Exercises reset values, write masks, read-only protection, write-one-to-
-- clear status bits, the idle read bus and the held last-read value.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

library regs_lib;
use regs_lib.bus_pkg.all;

entity reg_bank_tb is
  generic (
    COUNT  : positive := 8;
    ROUNDS : positive := 3);
end entity reg_bank_tb;

architecture sim of reg_bank_tb is
  constant PERIOD : time := 10 ns;

  signal clk       : std_ulogic := '0';
  signal rst       : std_ulogic := '1';
  signal wr_en     : std_ulogic := '0';
  signal waddr     : natural range 0 to COUNT - 1 := 0;
  signal wdata     : word_t     := (others => '0');
  signal rd_en     : std_ulogic := '0';
  signal raddr     : natural range 0 to COUNT - 1 := 0;
  signal events    : word_t     := (others => '0');
  signal rdata     : word_t;
  signal last_read : word_t;
  signal irq       : std_ulogic;
  signal done      : boolean    := false;
begin
  clk <= not clk after PERIOD / 2 when not done;

  dut : entity regs_lib.reg_bank
    generic map (COUNT => COUNT)
    port map (
      clk => clk, rst => rst, wr_en => wr_en, waddr => waddr, wdata => wdata,
      rd_en => rd_en, raddr => raddr, events => events, rdata => rdata,
      last_read => last_read, irq => irq);

  stimulus : process is
    variable model : word_array_t(0 to COUNT - 1);
    variable reads : natural := 0;

    procedure cycle is
    begin
      wait until falling_edge(clk);
    end procedure cycle;

    procedure write_reg (a : in natural; d : in word_t) is
    begin
      wr_en <= '1';
      waddr <= a;
      wdata <= d;
      cycle;
      wr_en    <= '0';
      model(a) := apply_write(descriptor(a), model(a), d);
    end procedure write_reg;

    procedure check_read (a : in natural) is
    begin
      rd_en <= '1';
      raddr <= a;
      wait for 1 ns;
      assert rdata = model(a)
        report "register " & natural'image(a) & " reads " & to_hstring(rdata)
               & ", expected " & to_hstring(model(a))
        severity failure;
      rd_en <= '0';
      wait for 1 ns;
      assert rdata = IDLE_WORD
        report "read bus not idle: " & to_hstring(rdata) severity failure;
      assert last_read = model(a)
        report "held value " & to_hstring(last_read) severity failure;
      reads := reads + 1;
      cycle;
    end procedure check_read;

    procedure check_all is
    begin
      for a in 0 to COUNT - 1 loop
        check_read(a);
      end loop;
    end procedure check_all;

    procedure raise (bits : in word_t) is
    begin
      events <= bits;
      cycle;
      events <= (others => '0');
      for a in model'range loop
        if descriptor(a).kind = w1c then
          model(a) := model(a) or (bits and descriptor(a).mask);
        end if;
      end loop;
    end procedure raise;

    function has_w1c return boolean is
    begin
      for a in 0 to COUNT - 1 loop
        if descriptor(a).kind = w1c then
          return true;
        end if;
      end loop;
      return false;
    end function has_w1c;

    variable data : word_t;
  begin
    for a in model'range loop
      model(a) := descriptor(a).reset;
    end loop;
    cycle;
    cycle;
    rst <= '0';
    cycle;
    assert rdata = IDLE_WORD report "bus driven while idle" severity failure;
    check_all;

    for round in 1 to ROUNDS loop
      for a in 0 to COUNT - 1 loop
        data := std_ulogic_vector(to_unsigned((a + 1) * 4099 * round mod 65536, 16));
        write_reg(a, data);
      end loop;
      check_all;
    end loop;

    if has_w1c then
      assert irq = '0' report "irq without events" severity failure;
      raise(x"0013");
      cycle;
      assert irq = '1' report "irq not raised" severity failure;
      raise(x"0100");                     -- outside the status mask
      check_all;
      for a in model'range loop
        if descriptor(a).kind = w1c then
          write_reg(a, x"0001");          -- clear one bit
        end if;
      end loop;
      check_all;
      assert irq = '1' report "irq dropped early" severity failure;
      for a in model'range loop
        if descriptor(a).kind = w1c then
          write_reg(a, x"FFFF");
        end if;
      end loop;
      cycle;
      assert irq = '0' report "irq not cleared" severity failure;
      check_all;
    end if;

    -- Reset again: every register returns to its reset value.
    rst <= '1';
    cycle;
    rst <= '0';
    for a in model'range loop
      model(a) := descriptor(a).reset;
    end loop;
    check_all;

    report "checked " & natural'image(reads) & " reads";
    report "guarded_regs: PASS";
    done <= true;
    std.env.finish;
  end process stimulus;
end architecture sim;
