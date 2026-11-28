program AnalysisDump;

{ What TidyTag 1.2's ReplayGain and BPM/key analysis make of the given files, for TidyTag 2's
  analysis cross-check (src-tauri/core/tests/golden_analysis.rs):
    analysisdump <file> [<file> ...]
  One JSON line per file, then one line with the album values over every measured file:
    {"file", "error", "loudness", "trackGain", "trackPeak", "bpm", "steady", "key", "clarity", "keyError"}
    {"album": "all", "gain", "peak"}
  Numbers are written as text with '.' so both sides compare the same digits. }

{$mode objfpc}{$H+}

uses
  {$IFDEF WINDOWS}Windows,{$ENDIF}
  Classes, SysUtils, Math, fpjson, AudioTypes, ReplayGain, MusicAnalysis;

var
  I: Integer;
  M: TRGMeasure;
  Ms: array of TRGMeasure;
  R: TAnalysisResult;
  Opt: TAnalysisOptions;
  O: TJSONObject;
  Gain, Peak: string;

function Num(X: Double; Digits: Integer): string;
begin
  if IsInfinite(X) then
  begin
    if X < 0 then Exit('-inf') else Exit('inf');
  end;
  if IsNan(X) then Exit('nan');
  Result := FloatToStrF(X, ffFixed, 18, Digits);
end;

begin
  SetMultiByteConversionCodePage(CP_UTF8);
  SetMultiByteFileSystemCodePage(CP_UTF8);
  {$IFDEF WINDOWS}SetConsoleOutputCP(CP_UTF8);{$ENDIF}
  SetTextCodePage(Output, CP_UTF8);
  DefaultFormatSettings.DecimalSeparator := '.';
  if ParamCount < 1 then
  begin
    WriteLn('Brug: analysisdump <fil> [<fil> ...]');
    Halt(2);
  end;
  Opt.DoBpm := True;
  Opt.DoKey := True;
  Opt.MinBpm := DefaultMinBpm;
  Ms := nil;
  for I := 1 to ParamCount do
  begin
    M := MeasureFile(ParamStr(I), nil);
    R := AnalyzeFile(ParamStr(I), Opt, nil);
    O := TJSONObject.Create;
    try
      O.Add('file', ExtractFileName(ParamStr(I)));
      O.Add('error', M.Error);
      O.Add('loudness', Num(M.Loudness, 6));
      O.Add('trackGain', TrackGainText(M));
      O.Add('trackPeak', RGPeakText(M.Peak));
      O.Add('bpm', Num(R.Bpm, 4));
      O.Add('steady', R.BpmSteady);
      O.Add('key', R.Key);
      O.Add('clarity', Num(R.KeyClarity, 4));
      O.Add('keyError', R.Error);
      WriteLn(O.AsJSON);
    finally
      O.Free;
    end;
    if M.Error = '' then
    begin
      SetLength(Ms, Length(Ms) + 1);
      Ms[High(Ms)] := M;
    end;
  end;
  AlbumValues(Ms, Gain, Peak);
  O := TJSONObject.Create;
  try
    O.Add('album', 'all');
    O.Add('gain', Gain);
    O.Add('peak', Peak);
    WriteLn(O.AsJSON);
  finally
    O.Free;
  end;
end.
