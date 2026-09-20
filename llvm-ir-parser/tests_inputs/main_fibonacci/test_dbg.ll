; ModuleID = 'main_fibonacci/test.c'
source_filename = "main_fibonacci/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !10 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !18, metadata !DIExpression()), !dbg !19
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !20, metadata !DIExpression()), !dbg !21
  %6 = call i32 @fibonacci(i32 noundef 10), !dbg !22
  ret i32 %6, !dbg !23
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define internal i32 @fibonacci(i32 noundef %0) #0 !dbg !24 {
  %2 = alloca i32, align 4
  %3 = alloca i32, align 4
  store i32 %0, ptr %3, align 4
  call void @llvm.dbg.declare(metadata ptr %3, metadata !27, metadata !DIExpression()), !dbg !28
  %4 = load i32, ptr %3, align 4, !dbg !29
  %5 = icmp eq i32 %4, 0, !dbg !31
  br i1 %5, label %6, label %7, !dbg !32

6:                                                ; preds = %1
  store i32 0, ptr %2, align 4, !dbg !33
  br label %19, !dbg !33

7:                                                ; preds = %1
  %8 = load i32, ptr %3, align 4, !dbg !35
  %9 = icmp eq i32 %8, 1, !dbg !37
  br i1 %9, label %10, label %11, !dbg !38

10:                                               ; preds = %7
  store i32 1, ptr %2, align 4, !dbg !39
  br label %19, !dbg !39

11:                                               ; preds = %7
  %12 = load i32, ptr %3, align 4, !dbg !41
  %13 = sub nsw i32 %12, 1, !dbg !42
  %14 = call i32 @fibonacci(i32 noundef %13), !dbg !43
  %15 = load i32, ptr %3, align 4, !dbg !44
  %16 = sub nsw i32 %15, 2, !dbg !45
  %17 = call i32 @fibonacci(i32 noundef %16), !dbg !46
  %18 = add nsw i32 %14, %17, !dbg !47
  store i32 %18, ptr %2, align 4, !dbg !48
  br label %19, !dbg !48

19:                                               ; preds = %11, %10, %6
  %20 = load i32, ptr %2, align 4, !dbg !49
  ret i32 %20, !dbg !49
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "main_fibonacci/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "ad70029c6fbb8782ccbb339cdd1415cc")
!2 = !{i32 7, !"Dwarf Version", i32 5}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{i32 1, !"wchar_size", i32 4}
!5 = !{i32 8, !"PIC Level", i32 2}
!6 = !{i32 7, !"PIE Level", i32 2}
!7 = !{i32 7, !"uwtable", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 2}
!9 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!10 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 13, type: !11, scopeLine: 14, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !17)
!11 = !DISubroutineType(types: !12)
!12 = !{!13, !13, !14}
!13 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!14 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !15, size: 64)
!15 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !16, size: 64)
!16 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!17 = !{}
!18 = !DILocalVariable(name: "argc", arg: 1, scope: !10, file: !1, line: 13, type: !13)
!19 = !DILocation(line: 13, column: 15, scope: !10)
!20 = !DILocalVariable(name: "argv", arg: 2, scope: !10, file: !1, line: 13, type: !14)
!21 = !DILocation(line: 13, column: 27, scope: !10)
!22 = !DILocation(line: 15, column: 9, scope: !10)
!23 = !DILocation(line: 15, column: 2, scope: !10)
!24 = distinct !DISubprogram(name: "fibonacci", scope: !1, file: !1, line: 1, type: !25, scopeLine: 1, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !0, retainedNodes: !17)
!25 = !DISubroutineType(types: !26)
!26 = !{!13, !13}
!27 = !DILocalVariable(name: "x", arg: 1, scope: !24, file: !1, line: 1, type: !13)
!28 = !DILocation(line: 1, column: 26, scope: !24)
!29 = !DILocation(line: 2, column: 6, scope: !30)
!30 = distinct !DILexicalBlock(scope: !24, file: !1, line: 2, column: 6)
!31 = !DILocation(line: 2, column: 8, scope: !30)
!32 = !DILocation(line: 2, column: 6, scope: !24)
!33 = !DILocation(line: 3, column: 3, scope: !34)
!34 = distinct !DILexicalBlock(scope: !30, file: !1, line: 2, column: 14)
!35 = !DILocation(line: 6, column: 6, scope: !36)
!36 = distinct !DILexicalBlock(scope: !24, file: !1, line: 6, column: 6)
!37 = !DILocation(line: 6, column: 8, scope: !36)
!38 = !DILocation(line: 6, column: 6, scope: !24)
!39 = !DILocation(line: 7, column: 3, scope: !40)
!40 = distinct !DILexicalBlock(scope: !36, file: !1, line: 6, column: 14)
!41 = !DILocation(line: 10, column: 19, scope: !24)
!42 = !DILocation(line: 10, column: 21, scope: !24)
!43 = !DILocation(line: 10, column: 9, scope: !24)
!44 = !DILocation(line: 10, column: 38, scope: !24)
!45 = !DILocation(line: 10, column: 40, scope: !24)
!46 = !DILocation(line: 10, column: 28, scope: !24)
!47 = !DILocation(line: 10, column: 26, scope: !24)
!48 = !DILocation(line: 10, column: 2, scope: !24)
!49 = !DILocation(line: 11, column: 1, scope: !24)
