; ModuleID = 'main_phi/test.c'
source_filename = "main_phi/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !10 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i8, align 1
  %7 = alloca i8, align 1
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !18, metadata !DIExpression()), !dbg !19
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !20, metadata !DIExpression()), !dbg !21
  %8 = load i32, ptr %4, align 4, !dbg !22
  %9 = icmp slt i32 %8, 3, !dbg !24
  br i1 %9, label %10, label %11, !dbg !25

10:                                               ; preds = %2
  store i32 -1, ptr %3, align 4, !dbg !26
  br label %36, !dbg !26

11:                                               ; preds = %2
  call void @llvm.dbg.declare(metadata ptr %6, metadata !28, metadata !DIExpression()), !dbg !30
  %12 = load ptr, ptr %5, align 8, !dbg !31
  %13 = getelementptr inbounds ptr, ptr %12, i64 1, !dbg !31
  %14 = load ptr, ptr %13, align 8, !dbg !31
  %15 = getelementptr inbounds i8, ptr %14, i64 0, !dbg !31
  %16 = load i8, ptr %15, align 1, !dbg !31
  %17 = sext i8 %16 to i32, !dbg !31
  %18 = icmp eq i32 %17, 97, !dbg !32
  %19 = zext i1 %18 to i8, !dbg !30
  store i8 %19, ptr %6, align 1, !dbg !30
  call void @llvm.dbg.declare(metadata ptr %7, metadata !33, metadata !DIExpression()), !dbg !34
  %20 = load ptr, ptr %5, align 8, !dbg !35
  %21 = getelementptr inbounds ptr, ptr %20, i64 2, !dbg !35
  %22 = load ptr, ptr %21, align 8, !dbg !35
  %23 = getelementptr inbounds i8, ptr %22, i64 0, !dbg !35
  %24 = load i8, ptr %23, align 1, !dbg !35
  %25 = sext i8 %24 to i32, !dbg !35
  %26 = icmp eq i32 %25, 98, !dbg !36
  %27 = zext i1 %26 to i8, !dbg !34
  store i8 %27, ptr %7, align 1, !dbg !34
  %28 = load i8, ptr %6, align 1, !dbg !37
  %29 = trunc i8 %28 to i1, !dbg !37
  br i1 %29, label %33, label %30, !dbg !38

30:                                               ; preds = %11
  %31 = load i8, ptr %7, align 1, !dbg !39
  %32 = trunc i8 %31 to i1, !dbg !39
  br label %33, !dbg !38

33:                                               ; preds = %30, %11
  %34 = phi i1 [ true, %11 ], [ %32, %30 ]
  %35 = zext i1 %34 to i32, !dbg !38
  store i32 %35, ptr %3, align 4, !dbg !40
  br label %36, !dbg !40

36:                                               ; preds = %33, %10
  %37 = load i32, ptr %3, align 4, !dbg !41
  ret i32 %37, !dbg !41
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "main_phi/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "c70790457d161deff3526a453b1992db")
!2 = !{i32 7, !"Dwarf Version", i32 5}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{i32 1, !"wchar_size", i32 4}
!5 = !{i32 8, !"PIC Level", i32 2}
!6 = !{i32 7, !"PIE Level", i32 2}
!7 = !{i32 7, !"uwtable", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 2}
!9 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!10 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 4, type: !11, scopeLine: 5, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !17)
!11 = !DISubroutineType(types: !12)
!12 = !{!13, !13, !14}
!13 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!14 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !15, size: 64)
!15 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !16, size: 64)
!16 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!17 = !{}
!18 = !DILocalVariable(name: "argc", arg: 1, scope: !10, file: !1, line: 4, type: !13)
!19 = !DILocation(line: 4, column: 14, scope: !10)
!20 = !DILocalVariable(name: "argv", arg: 2, scope: !10, file: !1, line: 4, type: !14)
!21 = !DILocation(line: 4, column: 26, scope: !10)
!22 = !DILocation(line: 6, column: 6, scope: !23)
!23 = distinct !DILexicalBlock(scope: !10, file: !1, line: 6, column: 6)
!24 = !DILocation(line: 6, column: 11, scope: !23)
!25 = !DILocation(line: 6, column: 6, scope: !10)
!26 = !DILocation(line: 7, column: 3, scope: !27)
!27 = distinct !DILexicalBlock(scope: !23, file: !1, line: 6, column: 16)
!28 = !DILocalVariable(name: "r", scope: !10, file: !1, line: 10, type: !29)
!29 = !DIBasicType(name: "_Bool", size: 8, encoding: DW_ATE_boolean)
!30 = !DILocation(line: 10, column: 7, scope: !10)
!31 = !DILocation(line: 10, column: 11, scope: !10)
!32 = !DILocation(line: 10, column: 22, scope: !10)
!33 = !DILocalVariable(name: "l", scope: !10, file: !1, line: 11, type: !29)
!34 = !DILocation(line: 11, column: 7, scope: !10)
!35 = !DILocation(line: 11, column: 11, scope: !10)
!36 = !DILocation(line: 11, column: 22, scope: !10)
!37 = !DILocation(line: 13, column: 9, scope: !10)
!38 = !DILocation(line: 13, column: 11, scope: !10)
!39 = !DILocation(line: 13, column: 14, scope: !10)
!40 = !DILocation(line: 13, column: 2, scope: !10)
!41 = !DILocation(line: 14, column: 1, scope: !10)
