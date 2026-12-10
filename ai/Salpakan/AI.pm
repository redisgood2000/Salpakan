package Salpakan::AI;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(choose_move);

# Pure strategy module. The Rust game engine supplies only legal candidates;
# Perl ranks them and returns the selected candidate index.
sub choose_move {
    my ($request) = @_;
    die "request must be a hash" unless ref($request) eq 'HASH';
    my $moves = $request->{legal_moves};
    die "legal_moves must be an array" unless ref($moves) eq 'ARRAY';
    return { selected_index => undef, reason => "no legal moves" } unless @$moves;

    my ($best_index, $best_score) = (0, -1e30);
    for my $i (0 .. $#$moves) {
        my $move = $moves->[$i];
        die "move must be a hash" unless ref($move) eq 'HASH';
        my $score = 0;
        $score += 1000 * ($move->{capture_value} // 0);
        $score += 10   * ($move->{position_value} // 0);
        $score += 2    * ($move->{mobility_value} // 0);
        $score += 0.001 * ($move->{tie_breaker} // 0);
        if ($score > $best_score) {
            ($best_index, $best_score) = ($i, $score);
        }
    }
    return { selected_index => 0 + $best_index, reason => "highest heuristic score" };
}
1;
