package Salpakan::AI;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(choose_move);

sub choose_move {
    my ($request) = @_;
    die "request must be a hash" unless ref($request) eq 'HASH';
    die "unsupported protocol_version" unless ($request->{protocol_version} // 0) == 1;
    my $moves = $request->{legal_moves};
    die "legal_moves must be an array" unless ref($moves) eq 'ARRAY';
    return { protocol_version => 1, selected_index => undef, reason => "no legal moves" } unless @$moves;

    my ($best_index, $best_score) = (0, -1e30);
    for my $i (0 .. $#$moves) {
        my $move = $moves->[$i];
        die "move must be a hash" unless ref($move) eq 'HASH';
        my $score = 1000 * ($move->{capture_value} // 0)
                  + 10 * ($move->{position_value} // 0)
                  + 2 * ($move->{mobility_value} // 0)
                  + 0.001 * ($move->{tie_breaker} // 0);
        die "non-finite move score" unless $score == $score && abs($score) < 1e100;
        if ($score > $best_score) { ($best_index, $best_score) = ($i, $score); }
    }
    return { protocol_version => 1, selected_index => 0 + $best_index, reason => "highest heuristic score" };
}
1;
