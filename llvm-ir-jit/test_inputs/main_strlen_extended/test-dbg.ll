; ModuleID = 'main_strlen_extended/test.c'
source_filename = "main_strlen_extended/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !10 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !18, metadata !DIExpression()), !dbg !19
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !20, metadata !DIExpression()), !dbg !21
  call void @llvm.dbg.declare(metadata ptr %6, metadata !22, metadata !DIExpression()), !dbg !23
  store i32 0, ptr %6, align 4, !dbg !23
  call void @llvm.dbg.declare(metadata ptr %7, metadata !24, metadata !DIExpression()), !dbg !26
  store i32 1, ptr %7, align 4, !dbg !26
  br label %8, !dbg !27

8:                                                ; preds = %21, %2
  %9 = load i32, ptr %7, align 4, !dbg !28
  %10 = load i32, ptr %4, align 4, !dbg !30
  %11 = icmp slt i32 %9, %10, !dbg !31
  br i1 %11, label %12, label %24, !dbg !32

12:                                               ; preds = %8
  %13 = load ptr, ptr %5, align 8, !dbg !33
  %14 = load i32, ptr %7, align 4, !dbg !35
  %15 = sext i32 %14 to i64, !dbg !33
  %16 = getelementptr inbounds ptr, ptr %13, i64 %15, !dbg !33
  %17 = load ptr, ptr %16, align 8, !dbg !33
  %18 = call i32 @strlen(ptr noundef %17), !dbg !36
  %19 = load i32, ptr %6, align 4, !dbg !37
  %20 = add nsw i32 %19, %18, !dbg !37
  store i32 %20, ptr %6, align 4, !dbg !37
  br label %21, !dbg !38

21:                                               ; preds = %12
  %22 = load i32, ptr %7, align 4, !dbg !39
  %23 = add nsw i32 %22, 1, !dbg !39
  store i32 %23, ptr %7, align 4, !dbg !39
  br label %8, !dbg !40, !llvm.loop !41

24:                                               ; preds = %8
  %25 = load i32, ptr %6, align 4, !dbg !44
  ret i32 %25, !dbg !45
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define internal i32 @strlen(ptr noundef %0) #0 !dbg !46 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !51, metadata !DIExpression()), !dbg !52
  call void @llvm.dbg.declare(metadata ptr %3, metadata !53, metadata !DIExpression()), !dbg !54
  store i32 0, ptr %3, align 4, !dbg !54
  br label %4, !dbg !55

4:                                                ; preds = %9, %1
  %5 = load ptr, ptr %2, align 8, !dbg !56
  %6 = load i8, ptr %5, align 1, !dbg !57
  %7 = sext i8 %6 to i32, !dbg !57
  %8 = icmp ne i32 %7, 0, !dbg !58
  br i1 %8, label %9, label %14, !dbg !55

9:                                                ; preds = %4
  %10 = load i32, ptr %3, align 4, !dbg !59
  %11 = add nsw i32 %10, 1, !dbg !59
  store i32 %11, ptr %3, align 4, !dbg !59
  %12 = load ptr, ptr %2, align 8, !dbg !61
  %13 = getelementptr inbounds i8, ptr %12, i32 1, !dbg !61
  store ptr %13, ptr %2, align 8, !dbg !61
  br label %4, !dbg !55, !llvm.loop !62

14:                                               ; preds = %4
  %15 = load i32, ptr %3, align 4, !dbg !64
  ret i32 %15, !dbg !65
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "main_strlen_extended/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "8aa14ec72890bf657c256dfd235e248d")
!2 = !{i32 7, !"Dwarf Version", i32 5}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{i32 1, !"wchar_size", i32 4}
!5 = !{i32 8, !"PIC Level", i32 2}
!6 = !{i32 7, !"PIE Level", i32 2}
!7 = !{i32 7, !"uwtable", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 2}
!9 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!10 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 10, type: !11, scopeLine: 11, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !17)
!11 = !DISubroutineType(types: !12)
!12 = !{!13, !13, !14}
!13 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!14 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !15, size: 64)
!15 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !16, size: 64)
!16 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!17 = !{}
!18 = !DILocalVariable(name: "argc", arg: 1, scope: !10, file: !1, line: 10, type: !13)
!19 = !DILocation(line: 10, column: 15, scope: !10)
!20 = !DILocalVariable(name: "argv", arg: 2, scope: !10, file: !1, line: 10, type: !14)
!21 = !DILocation(line: 10, column: 27, scope: !10)
!22 = !DILocalVariable(name: "len", scope: !10, file: !1, line: 12, type: !13)
!23 = !DILocation(line: 12, column: 6, scope: !10)
!24 = !DILocalVariable(name: "i", scope: !25, file: !1, line: 13, type: !13)
!25 = distinct !DILexicalBlock(scope: !10, file: !1, line: 13, column: 2)
!26 = !DILocation(line: 13, column: 11, scope: !25)
!27 = !DILocation(line: 13, column: 7, scope: !25)
!28 = !DILocation(line: 13, column: 18, scope: !29)
!29 = distinct !DILexicalBlock(scope: !25, file: !1, line: 13, column: 2)
!30 = !DILocation(line: 13, column: 22, scope: !29)
!31 = !DILocation(line: 13, column: 20, scope: !29)
!32 = !DILocation(line: 13, column: 2, scope: !25)
!33 = !DILocation(line: 14, column: 17, scope: !34)
!34 = distinct !DILexicalBlock(scope: !29, file: !1, line: 13, column: 33)
!35 = !DILocation(line: 14, column: 22, scope: !34)
!36 = !DILocation(line: 14, column: 10, scope: !34)
!37 = !DILocation(line: 14, column: 7, scope: !34)
!38 = !DILocation(line: 15, column: 2, scope: !34)
!39 = !DILocation(line: 13, column: 29, scope: !29)
!40 = !DILocation(line: 13, column: 2, scope: !29)
!41 = distinct !{!41, !32, !42, !43}
!42 = !DILocation(line: 15, column: 2, scope: !25)
!43 = !{!"llvm.loop.mustprogress"}
!44 = !DILocation(line: 16, column: 9, scope: !10)
!45 = !DILocation(line: 16, column: 2, scope: !10)
!46 = distinct !DISubprogram(name: "strlen", scope: !1, file: !1, line: 1, type: !47, scopeLine: 1, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !0, retainedNodes: !17)
!47 = !DISubroutineType(types: !48)
!48 = !{!13, !49}
!49 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !50, size: 64)
!50 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !16)
!51 = !DILocalVariable(name: "str", arg: 1, scope: !46, file: !1, line: 1, type: !49)
!52 = !DILocation(line: 1, column: 31, scope: !46)
!53 = !DILocalVariable(name: "len", scope: !46, file: !1, line: 2, type: !13)
!54 = !DILocation(line: 2, column: 6, scope: !46)
!55 = !DILocation(line: 3, column: 2, scope: !46)
!56 = !DILocation(line: 3, column: 10, scope: !46)
!57 = !DILocation(line: 3, column: 9, scope: !46)
!58 = !DILocation(line: 3, column: 14, scope: !46)
!59 = !DILocation(line: 4, column: 6, scope: !60)
!60 = distinct !DILexicalBlock(scope: !46, file: !1, line: 3, column: 23)
!61 = !DILocation(line: 5, column: 6, scope: !60)
!62 = distinct !{!62, !55, !63, !43}
!63 = !DILocation(line: 6, column: 2, scope: !46)
!64 = !DILocation(line: 7, column: 9, scope: !46)
!65 = !DILocation(line: 7, column: 2, scope: !46)
