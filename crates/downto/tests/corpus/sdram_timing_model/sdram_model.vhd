-- Behavioural SDRAM that stores data and checks the controller's command
-- timing against the timing record, counting every violation.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library sdram_lib;
use sdram_lib.sdram_pkg.all;

entity sdram_model is
  generic (
    TIMING   : sdram_timing_t := DEFAULT_TIMING;
    ROW_BITS : positive       := 4;
    COL_BITS : positive       := 4
  );
  port (
    clk        : in  std_ulogic;
    pins       : in  pins_t;
    ba         : in  bank_t;
    addr       : in  natural;
    dq_in      : in  data_t;
    dq_out     : out data_t;
    violations : out natural;
    commands   : out natural
  );
end entity sdram_model;

architecture behavioural of sdram_model is
begin
  device : process is
    constant WORDS : positive := 2 ** (ROW_BITS + COL_BITS);
    type cell_array is array (0 to WORDS - 1) of data_t;
    type storage_t is array (bank_t) of cell_array;
    type bank_state_t is record
      active   : boolean;
      row      : natural;
      t_act    : time;
      t_pre    : time;
      t_write  : time;
    end record bank_state_t;
    type bank_array is array (bank_t) of bank_state_t;

    variable mem      : storage_t := (others => (others => (others => 'U')));
    variable bank_st  : bank_array := (others => (active => false, row => 0,
                                                  t_act => -1 ms, t_pre => -1 ms,
                                                  t_write => -1 ms));
    variable t_ref    : time := 0 ns;
    variable t_rfc    : time := -1 ms;
    variable bad      : natural := 0;
    variable issued   : natural := 0;
    variable cmd      : sdram_cmd_t;

    procedure violation(constant what : in string) is
    begin
      bad := bad + 1;
      report "SDRAM timing violation at " & time'image(now) & ": " & what severity warning;
    end procedure violation;

    procedure require(constant ok : in boolean; constant what : in string) is
    begin
      if not ok then
        violation(what);
      end if;
    end procedure require;
  begin
    violations <= 0;
    commands   <= 0;
    loop
      wait until rising_edge(clk);
      cmd := decode(pins);
      next when cmd = cmd_nop;
      issued := issued + 1;
      case cmd is
        when cmd_act =>
          require(not bank_st(ba).active, "ACT to an active bank");
          require(now - bank_st(ba).t_pre >= TIMING.t_rp, "tRP before ACT");
          require(now - t_rfc >= TIMING.t_rfc, "tRFC before ACT");
          bank_st(ba).active := true;
          bank_st(ba).row    := addr;
          bank_st(ba).t_act  := now;
        when cmd_rd | cmd_wr =>
          require(bank_st(ba).active, sdram_cmd_t'image(cmd) & " to an idle bank");
          require(now - bank_st(ba).t_act >= TIMING.t_rcd, "tRCD");
          if cmd = cmd_wr then
            mem(ba)(bank_st(ba).row * 2 ** COL_BITS + addr) := dq_in;
            bank_st(ba).t_write := now;
          else
            dq_out <= mem(ba)(bank_st(ba).row * 2 ** COL_BITS + addr);
          end if;
        when cmd_pre =>
          require(now - bank_st(ba).t_act >= TIMING.t_ras, "tRAS");
          require(now - bank_st(ba).t_write >= TIMING.t_wr, "tWR");
          bank_st(ba).active := false;
          bank_st(ba).t_pre  := now;
        when cmd_ref =>
          for b in bank_t loop
            require(not bank_st(b).active, "REF with bank " & integer'image(b) & " active");
            require(now - bank_st(b).t_pre >= TIMING.t_rp, "tRP before REF");
          end loop;
          require(now - t_ref <= TIMING.t_refi,
                  "refresh interval " & time'image(now - t_ref));
          t_ref := now;
          t_rfc := now;
        when cmd_mrs | cmd_nop =>
          null;
      end case;
      violations <= bad;
      commands   <= issued;
    end loop;
  end process device;
end architecture behavioural;
